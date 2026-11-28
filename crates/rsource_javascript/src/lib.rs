use deno_core::{extension, op2, v8, JsRuntime, RuntimeOptions, OpState};

pub mod game_command;

use crate::game_command::{GameCommandQueue, GameCommand};


#[op2(fast)]
fn op_log(#[string] msg: String) {
    println!("[JS] {msg}");
}

#[op2(fast)]
fn op_addition(a: f64, b: f64) -> f64 {
    a + b
}

#[op2]
#[string]
fn op_greet(#[string] name: String) -> String {
    format!("Hello, {name}!")
}

#[op2(fast)]
fn op_speed(
    state: &mut OpState,
   speed: f32,
) {
    
    println!("[JS] {speed}");
    let queue = state.borrow::<GameCommandQueue>();

    queue.push(GameCommand::SetPlayerSpeed(speed));
}
extension!(game_api, ops = [op_log, op_addition, op_greet, op_speed]);

pub fn javascript(queue  : GameCommandQueue ) -> anyhow::Result<()> {
    let queue = GameCommandQueue::from(queue);

    let tokio_runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;

    let _guard = tokio_runtime.enter();

    let mut runtime = JsRuntime::new(RuntimeOptions {
        extensions: vec![game_api::init()],
        ..Default::default()
    });

    runtime.op_state().borrow_mut().put(queue);


    let script = std::fs::read_to_string("scripts/game.js")?;
   runtime.execute_script("game.js", script)?;

    Ok(())
}