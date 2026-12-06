
mod registry;
mod runtime;

pub use registry::{HudBindingType, HudDefinition, HudManifest, HudRegistry};
pub use runtime::{
    HudInstances, apply_hud_bindings, complete_hud_loads, create_ui_directory, start_hud,
    set_hud_visibility, unload_hud, update_hud,
};

use bevy::prelude::*;

pub fn setup_ui_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            ..default()
        },
    ));
}

pub fn discover_huds(game_data: Res<crate::game_data::GameData>, mut registry: ResMut<HudRegistry>) {
    let (discovered, diagnostics) = HudRegistry::discover(&game_data.paths.ui());
    for diagnostic in diagnostics {
        eprintln!("[HUD] {diagnostic}");
    }
    *registry = discovered;
}