use deno_core::{OpState, op2};

use crate::game_command::{GameCommand, GameCommandQueue};

#[op2(fast)]
pub(crate) fn op_log(#[string] msg: String) {
    println!("[JS] {msg}");
}

#[op2(fast)]
pub(crate) fn op_addition(a: f64, b: f64) -> f64 {
    a + b
}

#[op2]
#[string]
pub(crate) fn op_greet(#[string] name: String) -> String {
    format!("Hello, {name}!")
}

#[op2(fast)]
pub(crate) fn op_speed(state: &mut OpState, speed: f32) {
    println!("[JS] {speed}");
    let queue = state.borrow::<GameCommandQueue>();
    queue.push(GameCommand::SetPlayerSpeed(speed));
}
