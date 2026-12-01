use deno_core::{OpState, op2};

use crate::game_command::{GameCommand, GameCommandQueue, GameCommandResult};

#[op2(fast)]
pub(crate) fn op_log(#[string] msg: String) {
    println!("[JS] {msg}");
}

#[op2(fast)]
pub(crate) fn op_player_set_walk_speed(
    state: &mut OpState,
    request_id: u32,
    speed: f32,
) {
    let queue = state.borrow::<GameCommandQueue>();
    if !speed.is_finite() || speed <= 0.0 {
        queue.push_result(GameCommandResult {
            request_id,
            ok: false,
            value: None,
            error: Some("Player walk speed must be a finite number greater than zero".to_owned()),
        });
        return;
    }
    queue.push(GameCommand::SetPlayerWalkSpeed { request_id, speed });
}

#[op2(fast)]
pub(crate) fn op_player_set_run_speed(
    state: &mut OpState,
    request_id: u32,
    speed: f32,
) {
    let queue = state.borrow::<GameCommandQueue>();
    if !speed.is_finite() || speed <= 0.0 {
        queue.push_result(GameCommandResult {
            request_id,
            ok: false,
            value: None,
            error: Some("Player run speed must be a finite number greater than zero".to_owned()),
        });
        return;
    }
    queue.push(GameCommand::SetPlayerRunSpeed { request_id, speed });
}

#[op2(fast)]
pub(crate) fn op_map_load(
    state: &mut OpState,
    request_id: u32,
    #[string] path: String,
) {
    let queue = state.borrow::<GameCommandQueue>();
    if path.trim().is_empty() {
        queue.push_result(GameCommandResult {
            request_id,
            ok: false,
            value: None,
            error: Some("Map path must not be empty".to_owned()),
        });
        return;
    }
    queue.push(GameCommand::LoadMap { request_id, path });
}

#[op2(fast)]
pub(crate) fn op_map_unload(state: &mut OpState, request_id: u32) {
    state
        .borrow::<GameCommandQueue>()
        .push(GameCommand::UnloadMap { request_id });
}

#[op2(fast)]
pub(crate) fn op_map_current(state: &mut OpState, request_id: u32) {
    state
        .borrow::<GameCommandQueue>()
        .push(GameCommand::GetCurrentMap { request_id });
}

#[op2(fast)]
pub(crate) fn op_ui_load(
    state: &mut OpState,
    request_id: u32,
    #[string] hud_id: String,
) {
    state
        .borrow::<GameCommandQueue>()
        .push(GameCommand::LoadHud { request_id, hud_id });
}

#[op2(fast)]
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
                .push_result(GameCommandResult {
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
pub(crate) fn op_command_poll(state: &mut OpState) -> String {
    state.borrow::<GameCommandQueue>().take_results_json()
}
