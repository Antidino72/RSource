mod manifest;
mod commands;
mod game_data;
pub mod maps;
mod hud;

use bevy::{asset::AssetApp, prelude::*};
use avian3d::prelude::*;
use bevy_markup::BevyMarkupPlugin;
use rsource_controller::controller::{FpsControllerPlugin};
use rsource_javascript::JavascriptRuntime;

use crate::commands::perform_game_command;
use crate::game_data::{CommandQueue, GameData};
use crate::hud::{
    HudInstances, HudRegistry, apply_hud_bindings, complete_hud_loads, create_ui_directory,
    discover_huds, setup_ui_camera,
};
use crate::maps::{asset_source::MapAssetSourcePlugin, loader::MapRuntimePlugin};
use crate::manifest::window::{change_title, set_window_icon};
use crate::maps::map::{scene_colliders, setup_scene};



pub fn setup() -> Result<(), String> {

    let game_data = GameData::load().map_err(|error| format!("{error:#}"))?;
    create_ui_directory(&game_data);
    let ui_asset_root = game_data.paths.ui();
    let ui_asset_root = ui_asset_root.to_string_lossy().to_string();


    App::new()
            .register_asset_source(
            "hud",
            bevy::asset::io::AssetSourceBuilder::platform_default(&ui_asset_root, None),
        )
        .add_plugins((
            MapAssetSourcePlugin::default(),
            DefaultPlugins,
            BevyMarkupPlugin,
            MapRuntimePlugin,
        ))

        .insert_resource(game_data)
        .insert_resource(CommandQueue::default())


        .init_resource::<HudRegistry>()
        .init_resource::<HudInstances>()



        .insert_resource(GlobalAmbientLight  {
            brightness: 10000.0,
            ..default()
        })
        .insert_resource(ClearColor(Color::linear_rgb(0.83, 0.96, 0.96)))




        .add_plugins(PhysicsPlugins::default())
        .add_plugins(FpsControllerPlugin)
        .add_systems(
            Update,
            (
                scene_colliders,
                change_title,
                set_window_icon,
                perform_game_command,
                apply_hud_bindings,
                complete_hud_loads,
                javascript_update,
            ),
        )

        .add_systems(Startup,(
            start_integration,
            setup_scene,
            setup_ui_camera,
            discover_huds,
            scripting,
        ))
        .run();
    Ok(())
}





fn start_integration(game_data: Res<GameData>) {
    if let Some(discord) = game_data.client_discord.as_ref() {
        discord.update_activity("Starting RSource's Game").expect("Could not update Discord activity");
    } else {
        println!("Client Discord not found");
    }
}



fn scripting(world: &mut World) {
    let queue = world.resource::<CommandQueue>().command_queue.clone();
    let script_path = {
        let game_data = world.resource::<GameData>();
        game_data.paths.game_script(&game_data.manifest)
    };
    let script_path = match script_path {
        Ok(path) => path,
        Err(error) => {
            eprintln!("Error when resolving JavaScript script: {error:#}");
            return;
        }
    };

    match JavascriptRuntime::new(queue, &script_path) {
        Ok(runtime) => world.insert_non_send(runtime),
        Err(error) => eprintln!("Error when starting JavaScript: {error:#}"),
    }
}

fn javascript_update(
    runtime: Option<NonSendMut<JavascriptRuntime>>,
    time: Res<Time>,
) {
    let Some(mut runtime) = runtime else {
        return;
    };

    if let Err(error) = runtime.update(time.delta_secs()) {
        eprintln!("Error during JavaScript update event: {error:#}");
    }
}


/*
fn display_text(
    mut controller_query: Query<(&Transform, &LinearVelocity), With<LogicalPlayer>>,
    mut text_query: Query<&mut Text>,
) {
    for (transform, velocity) in &mut controller_query {
        for mut text in &mut text_query {
            text.0 = format!(
                "vel: {:.2}, {:.2}, {:.2}\npos: {:.2}, {:.2}, {:.2}\nspd: {:.2}",
                velocity.0.x,
                velocity.0.y,
                velocity.0.z,
                transform.translation.x,
                transform.translation.y,
                transform.translation.z,
                velocity.0.xz().length()
            );
        }
    }
}
*/