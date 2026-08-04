use crate::utils::manifest::read_manifest;
use crate::utils::mods_txt::read_mods_txt;
use crate::utils::paths::{is_valid_palworld_root, GamePaths};
use crate::api::nexus::{fetch_mod_info as nexus_fetch, get_user_profile as nexus_user_profile, NexusModInfo, NexusUserProfile};
use std::path::PathBuf;
use tauri::Manager;

#[tauri::command]
pub fn validate_game_root(path: String) -> Result<bool, String> {
    let p = PathBuf::from(path);
    Ok(is_valid_palworld_root(&p))
}

#[tauri::command]
pub fn install_mod(mod_id: u64, file_id: u64) -> Result<String, String> {
    Ok(format!("Would install mod {} file {}", mod_id, file_id))
}

#[derive(serde::Serialize)]
pub struct InstalledModView {
    pub mod_id: u64,
    pub file_id: u64,
    pub name: String,
    pub thumbnail_url: Option<String>,
    pub kind: String,
    pub enabled: bool,
}

#[tauri::command]
pub fn get_installed_mods(app: tauri::AppHandle, game_root: String) -> Result<Vec<InstalledModView>, String> {
    let app_data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let manifest = read_manifest(&app_data_dir);
    let paths = GamePaths { root: PathBuf::from(game_root) };
    let mods_txt_entries = read_mods_txt(&paths.mods_txt());

    let result = manifest
        .into_iter()
        .map(|m| {
            let enabled = match m.kind.as_str() {
                "ue4ss" => m
                    .ue4ss_mod_name
                    .as_ref()
                    .and_then(|name| mods_txt_entries.get(name))
                    .copied()
                    .unwrap_or(false),
                "standard_pak" => paths.standard_mods().join(format!("{}.pak", m.mod_id)).exists(),
                "logic_pak" => paths.logic_mods().join(format!("{}.pak", m.mod_id)).exists(),
                _ => false,
            };

            InstalledModView {
                mod_id: m.mod_id,
                file_id: m.file_id,
                name: m.name,
                thumbnail_url: m.thumbnail_url,
                kind: m.kind,
                enabled,
            }
        })
        .collect();

    Ok(result)
}

#[tauri::command]
pub async fn fetch_mod_info(api_key: String, mod_id: u64) -> Result<NexusModInfo, String> {
    nexus_fetch(&api_key, mod_id).await
}

#[tauri::command]
pub async fn get_nexus_user_profile(api_key: String) -> Result<NexusUserProfile, String> {
    nexus_user_profile(&api_key).await
}