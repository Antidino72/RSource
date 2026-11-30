use deno_core::{OpState, op2};

use crate::game_command::{GameCommand, GameCommandQueue, UiCommandResult};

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

#[op2]
pub(crate) fn op_ui_load(
    state: &mut OpState,
    request_id: u32,
    #[string] hud_id: String,
) {
    state
        .borrow::<GameCommandQueue>()
        .push(GameCommand::LoadHud { request_id, hud_id });
}

#[op2]
pub(crate) fn op_ui_update(
    state: &mut OpState,
    request_id: u32,
    instance_id: u32,
    #[string] values_json: String,
) {
    let values = match serde_json::from_str(&values_json) {
        Ok(values) => values,
        Err(error) => {
            eprintln!("[HUD] Invalid HUD bindings JSON: {error}");
            state
                .borrow::<GameCommandQueue>()
                .push_ui_result(UiCommandResult {
                    request_id,
                    ok: false,
                    value: None,
                    error: Some(format!("Invalid HUD bindings JSON: {error}")),
                });
            return;
        }
    };
    state.borrow::<GameCommandQueue>().push(GameCommand::UpdateHud {
        request_id,
        instance_id,
        values,
    });
}

#[op2(fast)]
pub(crate) fn op_ui_visibility(
    state: &mut OpState,
    request_id: u32,
    instance_id: u32,
    visible: bool,
) {
    state
        .borrow::<GameCommandQueue>()
        .push(GameCommand::SetHudVisibility {
            request_id,
            instance_id,
            visible,
        });
}

#[op2(fast)]
pub(crate) fn op_ui_unload(state: &mut OpState, request_id: u32, instance_id: u32) {
    state
        .borrow::<GameCommandQueue>()
        .push(GameCommand::UnloadHud {
            request_id,
            instance_id,
        });
}

#[op2]
#[string]
pub(crate) fn op_ui_poll(state: &mut OpState) -> String {
    state.borrow::<GameCommandQueue>().take_ui_results_json()
}
