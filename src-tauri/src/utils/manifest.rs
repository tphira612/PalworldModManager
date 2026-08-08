use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InstalledMod {
    pub mod_id: u64,
    pub file_id: u64,
    pub name: String,
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    pub kind: String, // "standard_pak" | "logic_pak" | "ue4ss"
    pub ue4ss_mod_name: Option<String>,
}

pub fn manifest_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("installed_mods.json")
}

pub fn read_manifest(app_data_dir: &Path) -> Vec<InstalledMod> {
    let path = manifest_path(app_data_dir);
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn write_manifest(app_data_dir: &Path, mods: &[InstalledMod]) -> std::io::Result<()> {
    let path = manifest_path(app_data_dir);
    let json = serde_json::to_string_pretty(mods)?;
    fs::write(path, json)
}