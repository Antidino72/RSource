use deno_core::{JsRuntime, RuntimeOptions, extension};
use game_command::GameCommandQueue;

pub mod events;
pub mod game_command;
pub mod ops;

use events::GameEvent;
use ops::{op_addition, op_greet, op_log, op_speed};

extension!(game_api, ops = [op_log, op_addition, op_greet, op_speed]);

pub struct JavascriptRuntime {
    runtime: JsRuntime,
    tokio_runtime: tokio::runtime::Runtime,
}

impl JavascriptRuntime {
    pub fn new(queue: GameCommandQueue) -> anyhow::Result<Self> {
        let tokio_runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()?;

        let runtime = {
            let _guard = tokio_runtime.enter();
            let mut runtime = JsRuntime::new(RuntimeOptions {
                extensions: vec![game_api::init()],
                ..Default::default()
            });

            runtime.op_state().borrow_mut().put(queue);
            let script = std::fs::read_to_string("scripts/game.js")?;
            runtime.execute_script("game.js", script)?;
            runtime
        };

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
