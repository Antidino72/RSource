use bevy::prelude::Resource;
use rsource_javascript::game_command::GameCommandQueue;
use rsource_ressources::manifest::manifest::Manifest;
use rsource_ressources::project_paths::ProjectPaths;
use rsource_ressources::projects_directories::RSourceDirectories;

#[derive(Resource)]
pub struct GameData {
    pub manifest: Manifest,
    pub paths: ProjectPaths,
}

impl Default for GameData {
    fn default() -> Self {
        let directories = match RSourceDirectories::new() {
            Ok(directories) => directories,
            Err(error) => panic!("{}", error),
        };

        let game_dir = match directories.game_dir("Game") {
            Ok(game_dir) => game_dir,
            Err(error) => panic!("{}", error),
        };

        let paths = ProjectPaths::new(&game_dir);
        let manifest = match Manifest::new(paths.manifest()) {
            Ok(manifest) => manifest,
            Err(error) => panic!("{}", error),
        };

        Self { manifest, paths }
    }
}


#[derive(Resource)]
pub struct CommandQueue{
    pub command_queue : GameCommandQueue
}

impl Default for CommandQueue {
    fn default() -> Self {
        Self {
            command_queue: GameCommandQueue::default(),
        }
    }
}