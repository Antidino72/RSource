mod manifest;
mod commands;
mod game_data;
pub mod maps;

use bevy::prelude::*;
use avian3d::prelude::*;
use rsource_controller::controller::{FpsControllerPlugin, LogicalPlayer};
use rsource_javascript::{javascript};
use crate::commands::perform_game_command;
use crate::game_data::{CommandQueue, GameData};
use crate::manifest::window::{change_title, set_window_icon};
use crate::maps::map::{scene_colliders, setup_scene};



pub fn setup() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(GameData::default())
        .insert_resource(CommandQueue::default())
        .insert_resource(GlobalAmbientLight  {
            brightness: 10000.0,
            ..default()
        })
        .insert_resource(ClearColor(Color::linear_rgb(0.83, 0.96, 0.96)))
        .add_plugins(PhysicsPlugins::default())
        .add_plugins(FpsControllerPlugin)
        .add_systems(
            Update,
            (scene_colliders, display_text),
        )

        .add_systems(Startup,(setup_scene,scripting))
        .add_systems(Update, (change_title,set_window_icon,perform_game_command))
        .run();

}



fn scripting(queue: Res<CommandQueue>){
    if let Err(error) = javascript(queue.command_queue.clone()) {
        eprintln!("Error when starting JavaScript: {error:#}");
    }
}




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
