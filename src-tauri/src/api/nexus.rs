use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NexusModInfo {
    pub mod_id: u64,
    pub name: String,
    pub summary: Option<String>,
    pub picture_url: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct NexusUserProfile {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub profile_url: Option<String>,
    #[serde(default)]
    pub user_id: Option<u64>,
}

pub async fn fetch_mod_info(api_key: &str, mod_id: u64) -> Result<NexusModInfo, String> {
    let url = format!("https://api.nexusmods.com/v1/games/palworld/mods/{}.json", mod_id);

    let client = reqwest::Client::new();
    let resp = client
        .get(&url)
        .header("apikey", api_key)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("Nexus API error: {}", resp.status()));
    }

    resp.json::<NexusModInfo>().await.map_err(|e| e.to_string())
}

pub async fn get_user_profile(api_key: &str) -> Result<NexusUserProfile, String> {
    let client = reqwest::Client::new();
    let resp = client
        .get("https://api.nexusmods.com/v1/users/validate.json")
        .header("apikey", api_key)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("Nexus API error: {}", resp.status()));
    }

    resp.json::<NexusUserProfile>().await.map_err(|e| e.to_string())
}