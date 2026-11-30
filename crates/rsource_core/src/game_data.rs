use bevy::prelude::Resource;
use anyhow::Context;
use rsource_javascript::game_command::GameCommandQueue;
use rsource_ressources::manifest::manifest::Manifest;
use rsource_ressources::project_paths::ProjectPaths;
use rsource_ressources::projects_directories::RSourceDirectories;

#[derive(Resource)]
pub struct GameData {
    pub manifest: Manifest,
    pub paths: ProjectPaths,
}

impl GameData {
    pub fn load() -> anyhow::Result<Self> {
        let directories = RSourceDirectories::new()
            .context("Unable to resolve RSource user directories")?;
        let game_dir = directories
            .game_dir("Game")
            .context("Unable to resolve the Game data directory")?;
        let paths = ProjectPaths::new(&game_dir);
        let manifest = Manifest::new(paths.manifest())
            .with_context(|| format!("Unable to load {}", paths.manifest().display()))?;

        Ok(Self { manifest, paths })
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