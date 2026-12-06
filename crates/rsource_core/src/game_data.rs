use bevy::prelude::Resource;
use anyhow::Context;
use integration::commands::commands::ClientDiscord;
use rsource_javascript::game_command::GameCommandQueue;
use rsource_ressources::manifest::manifest::Manifest;
use rsource_ressources::project_paths::ProjectPaths;
use rsource_ressources::projects_directories::RSourceDirectories;

#[derive(Resource)]
pub struct GameData {
    pub manifest: Manifest,
    pub paths: ProjectPaths,
    pub client_discord: Option<ClientDiscord>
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


        let application_id = manifest.get_discord_application_id();
        let discord = if application_id != 0 {
            Some(ClientDiscord::new(application_id))
        } else {
            None
        };


        Ok(Self { manifest, paths, client_discord: discord })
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