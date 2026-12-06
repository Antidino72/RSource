use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Integration{
    pub(crate) discord: DiscordIntegration,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct DiscordIntegration{
    pub client_id : u64,
    pub enabled : bool
}