use std::path::{Path, PathBuf};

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
        self.root.join("manifest.json")
    }

    pub fn assets(&self) -> PathBuf {
        self.root.join("assets")
    }

    pub fn maps(&self) -> PathBuf {
        self.root.join("maps")
    }
}