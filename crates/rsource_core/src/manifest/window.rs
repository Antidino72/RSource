use bevy::prelude::*;
use bevy::winit::WINIT_WINDOWS;
use bevy::ecs::system::NonSendMarker;
use winit::window::Icon;
use crate::game_data::GameData;

pub fn change_title(mut window: Single<&mut Window>, game_info: Res<GameData>) {
    window.title = game_info.manifest.name.clone();
}

pub fn set_window_icon(
    manifest: Res<GameData>,
    _main_thread: NonSendMarker,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }

    let Some(icon_path) = manifest.manifest.icon.as_ref() else {
        *done = true;
        return;
    };

    let path = manifest.paths.root().join(icon_path);

    let Ok(image) = image::open(path) else {
        warn!("Unable to load game icon");
        *done = true;
        return;
    };

    let image = image.to_rgba8();
    let (width, height) = image.dimensions();

    let Ok(icon) = Icon::from_rgba(image.into_raw(), width, height) else {
        warn!("Invalid game icon");
        *done = true;
        return;
    };

    WINIT_WINDOWS.with_borrow(|windows| {
        for window in windows.windows.values() {
            window.set_window_icon(Some(icon.clone()));
        }
    });

    *done = true;
}