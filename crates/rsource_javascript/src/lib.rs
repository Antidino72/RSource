use deno_core::{FsModuleLoader, JsRuntime, ModuleSpecifier, RuntimeOptions, extension};
use game_command::GameCommandQueue;
use anyhow::Context;
use std::{path::Path, rc::Rc};

pub mod events;
pub mod game_command;
pub mod ops;

use events::GameEvent;
use ops::{
    op_command_poll, op_log, op_map_current, op_map_load,
    op_map_unload, op_player_set_run_speed, op_player_set_walk_speed, op_ui_load,
    op_ui_unload, op_ui_update, op_ui_visibility,
};

extension!(game_api, ops = [
    op_log,
    op_player_set_walk_speed,
    op_player_set_run_speed,
    op_map_load,
    op_map_unload,
    op_map_current,
    op_ui_load,
    op_ui_update,
    op_ui_visibility,
    op_ui_unload,
    op_command_poll,
]);

pub struct JavascriptRuntime {
    runtime: JsRuntime,
    tokio_runtime: tokio::runtime::Runtime,
}

impl JavascriptRuntime {
    pub fn new(queue: GameCommandQueue, script_path: &Path) -> anyhow::Result<Self> {
        let module_specifier = ModuleSpecifier::from_file_path(script_path).map_err(|_| {
            anyhow::anyhow!("Invalid JavaScript module path: {}", script_path.display())
        })?;
        let tokio_runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()?;

        let mut runtime = {
            let _guard = tokio_runtime.enter();
            let runtime = JsRuntime::new(RuntimeOptions {
                module_loader: Some(Rc::new(FsModuleLoader)),
                extensions: vec![game_api::init()],
                ..Default::default()
            });

            runtime.op_state().borrow_mut().put(queue);
            runtime
        };
        runtime
            .execute_script(
                "bootstrap.js",
                include_str!("../../../tools/rsource_build/dist/game.bundle.js"),
            )
            .context("Failed to initialize the RSource JavaScript SDK")?;
        tokio_runtime.block_on(async {
            let module_id = runtime
                .load_main_es_module(&module_specifier)
                .await
                .with_context(|| {
                    format!("Failed to load game module at {}", script_path.display())
                })?;
            let evaluation = runtime.mod_evaluate(module_id);
            runtime.run_event_loop(Default::default()).await?;
            evaluation.await?;
            Ok::<_, anyhow::Error>(())
        })?;

        let mut javascript = Self {
            runtime,
            tokio_runtime,
        };

        javascript.dispatch(GameEvent::Start)?;
        Ok(javascript)
    }

    pub fn update(&mut self, delta_seconds: f32) -> anyhow::Result<()> {
        self.dispatch(GameEvent::Update(delta_seconds))
    }

    fn dispatch(&mut self, event: GameEvent) -> anyhow::Result<()> {
        let _guard = self.tokio_runtime.enter();
        events::dispatch(&mut self.runtime, event)
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use super::{JavascriptRuntime, game_command::{GameCommand, GameCommandQueue}};

    static NEXT_SCRIPT_ID: AtomicUsize = AtomicUsize::new(0);

    struct TestScript(PathBuf);

    impl TestScript {
        fn new(source: &str) -> Self {
            let id = NEXT_SCRIPT_ID.fetch_add(1, Ordering::Relaxed);
            let directory = std::env::temp_dir().join(format!(
                "rsource-js-runtime-{}-{id}",
                std::process::id()
            ));
            fs::create_dir_all(&directory).expect("create test script directory");
            let path = directory.join("game.js");
            fs::write(&path, source).expect("write test script");
            Self(path)
        }
    }

    impl Drop for TestScript {
        fn drop(&mut self) {
            if let Some(directory) = self.0.parent() {
                let _ = fs::remove_dir_all(directory);
            }
        }
    }

    #[test]
    fn sdk_is_initialized_and_runtime_state_persists_across_updates() {
        let script = TestScript::new(
            r#"
                globalThis.updateCount = 0;
                globalThis.onStart = () => {
                    RSource.logger.info("runtime started");
                    void RSource.player.setSpeed(5);
                    void RSource.map.load("test.rsmap");
                    void RSource.map.current();
                    void RSource.map.unload();
                    void RSource.ui.loadHud("test");
                };
                globalThis.onUpdate = () => {
                    globalThis.updateCount += 1;
                    if (globalThis.updateCount === 2) {
                        void RSource.player.setRunSpeed(8);
                    }
                };
            "#,
        );
        let queue = GameCommandQueue::default();
        let mut runtime = JavascriptRuntime::new(queue.clone(), &script.0)
            .expect("initialize runtime and load SDK");

        assert_eq!(queue.len(), 5);
        runtime.update(1.0 / 60.0).expect("first update");
        assert_eq!(queue.len(), 5);
        runtime.update(1.0 / 60.0).expect("second update");
        assert_eq!(queue.len(), 6);

        let mut saw_walk_speed = false;
        let mut saw_run_speed = false;
        let mut saw_map_commands = 0;
        let mut saw_hud_load = false;
        queue.execute_pending(|command| match command {
            GameCommand::SetPlayerWalkSpeed { speed, .. } => {
                assert_eq!(speed, 5.0);
                saw_walk_speed = true;
            }
            GameCommand::SetPlayerRunSpeed { speed, .. } => {
                assert_eq!(speed, 8.0);
                saw_run_speed = true;
            }
            GameCommand::LoadMap { path, .. } => {
                assert_eq!(path, "test.rsmap");
                saw_map_commands += 1;
            }
            GameCommand::GetCurrentMap { .. } | GameCommand::UnloadMap { .. } => {
                saw_map_commands += 1;
            }
            GameCommand::LoadHud { hud_id, .. } => {
                assert_eq!(hud_id, "test");
                saw_hud_load = true;
            }
            _ => panic!("unexpected command from SDK integration test"),
        });
        assert!(saw_walk_speed);
        assert!(saw_run_speed);
        assert_eq!(saw_map_commands, 3);
        assert!(saw_hud_load);
    }

    #[test]
    fn game_event_exceptions_are_returned_to_the_engine() {
        let script = TestScript::new(
            r#"
                globalThis.onUpdate = () => {
                    throw new Error("expected update failure");
                };
            "#,
        );
        let mut runtime = JavascriptRuntime::new(GameCommandQueue::default(), &script.0)
            .expect("initialize runtime");

        let error = runtime.update(1.0 / 60.0).expect_err("update should fail");
        assert!(format!("{error:#}").contains("expected update failure"));
    }

    #[test]
    fn promise_callbacks_resolve_after_execute_script() {
        let script = TestScript::new("");
        let mut javascript = JavascriptRuntime::new(GameCommandQueue::default(), &script.0)
            .expect("initialize runtime");

        javascript
            .runtime
            .execute_script(
                "promise-resolution.js",
                r#"
                    globalThis.promiseState = "pending";
                    Promise.resolve("resolved").then(value => {
                        globalThis.promiseState = value;
                    });
                "#,
            )
            .expect("schedule promise callback");

        javascript
            .tokio_runtime
            .block_on(javascript.runtime.run_event_loop(Default::default()))
            .expect("run JavaScript event loop");

        javascript
            .runtime
            .execute_script(
                "promise-resolution-check.js",
                r#"
                    if (globalThis.promiseState !== "resolved") {
                        throw new Error("promise callback did not resolve");
                    }
                "#,
            )
            .expect("verify promise callback resolved");
    }
}
