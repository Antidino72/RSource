use deno_core::{FsModuleLoader, JsRuntime, ModuleSpecifier, RuntimeOptions, extension};
use game_command::GameCommandQueue;
use anyhow::Context;
use std::{path::Path, rc::Rc};

pub mod events;
pub mod game_command;
pub mod ops;

use events::GameEvent;
use ops::{
    op_addition, op_greet, op_log, op_speed, op_ui_load, op_ui_poll, op_ui_unload,
    op_ui_update, op_ui_visibility,
};

extension!(game_api, ops = [
    op_log,
    op_addition,
    op_greet,
    op_speed,
    op_ui_load,
    op_ui_update,
    op_ui_visibility,
    op_ui_unload,
    op_ui_poll,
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


        match runtime.execute_script("bootstrap.js",include_str!("../../../tools/rsource_build/dist/game.bundle.js")) {
            Ok(_) => {println!("[Rust] Bootstrap initialized")}
            Err(e) => {println!("[Rust] Bootstrap failed: {:?}", e)}
        };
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
