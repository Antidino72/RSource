
use bevy::prelude::*;
use bevy_markup::prelude::*;



pub fn setup_hud(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut fonts: ResMut<FontFamilies>,
) {
    commands.spawn(Camera2d);


    commands.insert_resource(
        DefaultStylesheet::new(asset_server.load("ui/theme.css"))
    );
    commands.spawn((
        HtmlUi::new(asset_server.load("ui/hud.html")),
        TemplateContext::new()
            .with("health", &100)
            .with("armor", &50)
            .with("ammo", &30)
            .with("max_ammo", &120)
            .with("weapon_name", "Pistol"),
        Node { flex_direction: FlexDirection::Column, ..default() },
    ));
}