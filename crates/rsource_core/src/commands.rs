use bevy::prelude::{Query, Res};
use rsource_controller::controller::FpsController;
use rsource_javascript::game_command::GameCommand;
use crate::{CommandQueue};

pub fn perform_game_command(
    game_queue: Res<CommandQueue>,
    mut controllers: Query<&mut FpsController>,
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
        }

    });
}
