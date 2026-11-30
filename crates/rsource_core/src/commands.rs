use bevy::{asset::AssetServer, prelude::*};
use serde_json::Value;
use rsource_controller::controller::FpsController;
use rsource_javascript::game_command::{GameCommand, UiCommandResult};
use crate::{
    CommandQueue,
    hud::{HudInstances, HudRegistry, set_hud_visibility, start_hud, unload_hud, update_hud},
};

pub fn perform_game_command(
    game_queue: Res<CommandQueue>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut controllers: Query<&mut FpsController>,
    registry: Res<HudRegistry>,
    mut hud_instances: ResMut<HudInstances>,
) {
    game_queue.command_queue.execute_pending(|command| {
        match command {
            GameCommand::SetPlayerSpeed(speed) => {
                println!("New speed: {speed}");
                for mut controller in &mut controllers {
                    controller.walk_speed = speed;
                }
            }

            GameCommand::SetPlayerPosition(position) => {
                println!("New position: {position:?}");
            }

            GameCommand::SpawnEntity(name) => {
                println!("Spawn: {name}");
            }

            GameCommand::DestroyEntity(name) => {
                println!("Destroy: {name}");
            }

            GameCommand::LoadHud { request_id, hud_id } => {
                let Some(definition) = registry.get(&hud_id) else {
                    push_ui_error(
                        &game_queue,
                        request_id,
                        format!("Unknown HUD manifest {hud_id:?}"),
                    );
                    return;
                };
                start_hud(
                    &mut hud_instances,
                    &mut commands,
                    &asset_server,
                    definition,
                    request_id,
                );
            }

            GameCommand::UpdateHud {
                request_id,
                instance_id,
                values,
            } => {
                match update_hud(&mut hud_instances, &registry, instance_id, values) {
                    Ok(()) => push_ui_success(&game_queue, request_id, Value::Null),
                    Err(error) => push_ui_error(&game_queue, request_id, error),
                }
            }

            GameCommand::SetHudVisibility {
                request_id,
                instance_id,
                visible,
            } => {
                match set_hud_visibility(&hud_instances, &mut commands, instance_id, visible) {
                    Ok(()) => push_ui_success(&game_queue, request_id, Value::Null),
                    Err(error) => push_ui_error(&game_queue, request_id, error),
                }
            }

            GameCommand::UnloadHud {
                request_id,
                instance_id,
            } => match unload_hud(&mut hud_instances, &mut commands, &game_queue, instance_id) {
                Ok(()) => push_ui_success(&game_queue, request_id, Value::Null),
                Err(error) => push_ui_error(&game_queue, request_id, error),
            },
        }

    });
}

fn push_ui_success(queue: &CommandQueue, request_id: u32, value: Value) {
    queue.command_queue.push_ui_result(UiCommandResult {
        request_id,
        ok: true,
        value: Some(value),
        error: None,
    });
}

fn push_ui_error(queue: &CommandQueue, request_id: u32, error: String) {
    eprintln!("[HUD] {error}");
    queue.command_queue.push_ui_result(UiCommandResult {
        request_id,
        ok: false,
        value: None,
        error: Some(error),
    });
}
