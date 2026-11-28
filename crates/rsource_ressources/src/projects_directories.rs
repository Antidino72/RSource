use directories::BaseDirs;
use std::path::PathBuf;

pub struct RSourceDirectories {
    pub root: PathBuf,
}

impl RSourceDirectories {
    pub fn new() -> anyhow::Result<Self> {
        let base_dirs = BaseDirs::new()
            .ok_or_else(|| anyhow::anyhow!("Could not find user directories"))?;

        let root = base_dirs.data_local_dir().join("RSource");

        std::fs::create_dir_all(&root)?;

        Ok(Self { root })
    }
    pub fn game_dir(&self, game_name: &str) -> anyhow::Result<PathBuf>{
        let path = self.root.join(game_name);

        std::fs::create_dir_all(&path)?;

        Ok(path)
    }
}