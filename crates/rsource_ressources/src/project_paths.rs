use std::path::{Path, PathBuf};
use crate::manifest::manifest::Manifest;

pub struct ProjectPaths {
    root: PathBuf,
}

impl ProjectPaths {
    pub fn new(path : &PathBuf) -> Self {



       ProjectPaths { root: path.to_path_buf()}
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn manifest(&self) -> PathBuf {
        self.root.join("rsource.manifest.json")
    }

    pub fn assets(&self) -> PathBuf {
        self.root.join("assets")
    }

    pub fn maps(&self) -> PathBuf {
        self.root.join("maps")
    }

    pub fn ui(&self) -> PathBuf {
        self.root.join("ui")
    }

    pub fn game_script(&self, manifest: &Manifest) -> anyhow::Result<PathBuf> {
        let script = manifest
            .script
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("The manifest does not specify a game script"))?;

        Ok(self.root.join(script))
    }
}