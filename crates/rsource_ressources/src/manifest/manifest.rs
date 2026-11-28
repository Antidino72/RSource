use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use log::info;

#[derive(Serialize, Deserialize, Debug)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub authors: Option<Vec<String>>,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub script: Option<String>,
}
impl Manifest {
    pub fn new(path: PathBuf) -> anyhow::Result<Manifest> {
        info!("Loading manifest.json at {:?}", path);

        let file = File::open(&path)?;
        let reader = BufReader::new(file);

        let manifest: Manifest = serde_json::from_reader(reader)?;

        info!("Manifest loaded successfully: {}", manifest.name);

        Ok(manifest)
    }
}
