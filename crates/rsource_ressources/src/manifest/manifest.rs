use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use log::info;
use crate::manifest::integration::Integration;

#[derive(Serialize, Deserialize, Debug)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub authors: Option<Vec<String>>,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub script: Option<String>,
    pub integration: Option<Integration>,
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
    pub fn get_integration(&self) -> Option<&Integration> {
        self.integration.as_ref()
    }
    pub fn get_discord_application_id(&self) -> u64 {
        let integration = match self.get_integration() {
            Some(integration) => {integration}
            None => {println!("No integration found in manifest.json"); return 0;}
        };
        integration.discord.client_id
    }
}
