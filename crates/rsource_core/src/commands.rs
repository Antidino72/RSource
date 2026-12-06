use std::path::{Component, Path, PathBuf};

use bevy::{asset::AssetServer, prelude::*};
use serde_json::Value;
use rsource_controller::controller::FpsController;
use rsource_javascript::game_command::{GameCommand, GameCommandResult};
use crate::{
    CommandQueue,
    game_data::GameData,
    hud::{HudInstances, HudRegistry, set_hud_visibility, start_hud, unload_hud, update_hud},
    maps::{
        asset_source::MapAssetSource,
        loader::{MapRuntimeState, PreparedMap},
    },
};

pub fn perform_game_command(
    game_queue: Res<CommandQueue>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut controllers: Query<&mut FpsController>,
    mut map_state: ResMut<MapRuntimeState>,
    map_assets: Res<MapAssetSource>,
    game_data: Res<GameData>,
    registry: Res<HudRegistry>,
    mut hud_instances: ResMut<HudInstances>,
) {
    game_queue.command_queue.execute_pending(|command| {
        match command {




            GameCommand::SetPlayerWalkSpeed { request_id, speed } => {
                if !speed.is_finite() || speed <= 0.0 {
                    push_error(&game_queue, request_id, "Player walk speed must be finite and greater than zero".to_owned());
                    return;
                }
                let mut found_player = false;
                for mut controller in &mut controllers {
                    controller.walk_speed = speed;
                    found_player = true;
                }
                if found_player {
                    push_success(&game_queue, request_id, Value::Null);
                } else {
                    push_error(&game_queue, request_id, "Cannot set walk speed: no player controller is active".to_owned());
                }
            }

            GameCommand::SetPlayerRunSpeed { request_id, speed } => {
                if !speed.is_finite() || speed <= 0.0 {
                    push_error(&game_queue, request_id, "Player run speed must be finite and greater than zero".to_owned());
                    return;
                }
                let mut found_player = false;
                for mut controller in &mut controllers {
                    controller.run_speed = speed;
                    found_player = true;
                }
                if found_player {
                    push_success(&game_queue, request_id, Value::Null);
                } else {
                    push_error(&game_queue, request_id, "Cannot set run speed: no player controller is active".to_owned());
                }
            }

            GameCommand::LoadMap { request_id, path } => {
                let result = resolve_map_path(&game_data, &path)
                    .and_then(|path| PreparedMap::load(&path).map_err(|error| format!("{error:#}")))
                    .and_then(|map| {
                        map_state
                            .load(map, &map_assets, &mut commands)
                            .map_err(|error| format!("Unable to mount map resources: {error:#}"))
                    });
                match result {
                    Ok(metadata) => match serde_json::to_value(metadata) {
                        Ok(metadata) => push_success(&game_queue, request_id, metadata),
                        Err(error) => push_error(
                            &game_queue,
                            request_id,
                            format!("Unable to serialize loaded map metadata: {error}"),
                        ),
                    },
                    Err(error) => push_error(&game_queue, request_id, error),
                }
            }

            GameCommand::UnloadMap { request_id } => {
                match map_state.unload(&map_assets, &mut commands) {
                    Ok(()) => push_success(&game_queue, request_id, Value::Null),
                    Err(error) => push_error(
                        &game_queue,
                        request_id,
                        format!("Unable to unload current map: {error:#}"),
                    ),
                }
            }

            GameCommand::GetCurrentMap { request_id } => {
                match map_state.current_metadata() {
                    Some(metadata) => match serde_json::to_value(metadata) {
                        Ok(metadata) => push_success(&game_queue, request_id, metadata),
                        Err(error) => push_error(
                            &game_queue,
                            request_id,
                            format!("Unable to serialize current map metadata: {error}"),
                        ),
                    },
                    None => push_success(&game_queue, request_id, Value::Null),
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


                info!("[HUD] Load HUD manifest {hud_id:?}");


                let Some(definition) = registry.get(&hud_id) else {
                    push_error(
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
                match update_hud(&mut hud_instances, &registry, instance_id, values.clone()) {
                    Ok(()) => {
                        push_success(&game_queue, request_id, Value::Null);
                    },
                    Err(error) => push_error(&game_queue, request_id, error),
                }
            }

            GameCommand::SetHudVisibility {
                request_id,
                instance_id,
                visible,
            } => {
                match set_hud_visibility(&mut hud_instances, &mut commands, instance_id, visible) {
                    Ok(()) => push_success(&game_queue, request_id, Value::Null),
                    Err(error) => push_error(&game_queue, request_id, error),
                }
            }

            GameCommand::UnloadHud {
                request_id,
                instance_id,
            } => match unload_hud(&mut hud_instances, &mut commands, &game_queue, instance_id) {
                Ok(()) => push_success(&game_queue, request_id, Value::Null),
                Err(error) => push_error(&game_queue, request_id, error),
            },
            GameCommand::UpdateDiscordActivity { request_id, activity } => {
                if let Some(discord) = game_data.client_discord.as_ref() {
                    match discord.update_activity(&activity) {
                        Ok(()) => push_success(&game_queue, request_id, Value::Null),
                        Err(error) => push_error(
                            &game_queue,
                            request_id,
                            format!("Unable to update Discord activity: {error:#}"),
                        ),
                    }
                } else {
                    push_error(
                        &game_queue,
                        request_id,
                        "Cannot update Discord activity: no Discord integration is active".to_owned(),
                    );
                }
            }
 //           _ => {println!("[GameCommand] Unhandled command: {command:?}");}
        }

    });
}

fn resolve_map_path(game_data: &GameData, relative: &str) -> Result<PathBuf, String> {
    let path = Path::new(relative);
    if relative.is_empty()
        || relative.contains('\\')
        || relative.contains(':')
        || path.is_absolute()
        || path.components().any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("Map path must be a normalized relative path under Game/maps".to_owned());
    }
    if !matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("rsmap" | "rscmap")
    ) {
        return Err(format!(
            "Unsupported map path {relative:?}; expected a .rsmap or .rscmap file"
        ));
    }

    let root = game_data
        .paths
        .maps()
        .canonicalize()
        .map_err(|error| format!("Cannot access Game/maps directory: {error}"))?;
    let resolved = root.join(path).canonicalize().map_err(|error| {
        format!("Cannot resolve map {relative:?} under {}: {error}", root.display())
    })?;
    if !resolved.starts_with(&root) || !resolved.is_file() {
        return Err(format!("Map path {relative:?} must resolve to a file under Game/maps"));
    }
    Ok(resolved)
}

fn push_success(queue: &CommandQueue, request_id: u32, value: Value) {
    queue.command_queue.push_result(GameCommandResult {
        request_id,
        ok: true,
        value: Some(value),
        error: None,
    });
}

fn push_error(queue: &CommandQueue, request_id: u32, error: String) {
    eprintln!("[JavaScript command] {error}");
    queue.command_queue.push_result(GameCommandResult {
        request_id,
        ok: false,
        value: None,
        error: Some(error),
    });
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use rsource_ressources::{
        manifest::manifest::Manifest,
        project_paths::ProjectPaths,
    };

    use super::{GameData, resolve_map_path};

    static NEXT_TEMP_DIR: AtomicUsize = AtomicUsize::new(0);

    struct TempDirectory(PathBuf);

    impl TempDirectory {
        fn new() -> Self {
            let id = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
            let root = std::env::temp_dir().join(format!(
                "rsource-map-command-{}-{id}",
                std::process::id()
            ));
            let game_dir = root.join("Game");
            fs::create_dir_all(game_dir.join("maps")).expect("create test maps directory");
            Self(root)
        }

        fn game_data(&self) -> GameData {
            let game_dir = self.0.join("Game");
            GameData {
                manifest: Manifest {
                    name: "test".to_owned(),
                    version: "0.1.0".to_owned(),
                    authors: None,
                    description: None,
                    icon: None,
                    script: None,
                    integration: None,
                },
                paths: ProjectPaths::new(&game_dir),
                client_discord: None,
            }
        }
    }

    impl Drop for TempDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn resolves_only_existing_map_files_inside_the_maps_directory() {
        let directory = TempDirectory::new();
        let map_file = directory.0.join("Game/maps/test.rsmap");
        fs::write(&map_file, "{}").expect("write map fixture");
        let game_data = directory.game_data();

        assert_eq!(
            resolve_map_path(&game_data, "test.rsmap").expect("resolve map"),
            map_file.canonicalize().expect("canonicalize map")
        );
        assert!(resolve_map_path(&game_data, "../test.rsmap")
            .unwrap_err()
            .contains("normalized relative path"));
        assert!(resolve_map_path(&game_data, "test.json")
            .unwrap_err()
            .contains(".rsmap or .rscmap"));
    }
}
