use crate::api::nexus::{fetch_mod_info as nexus_fetch, get_user_profile as nexus_user_profile, NexusModInfo, NexusUserProfile};
use crate::nexus_auth::get_stored_api_key;
use crate::utils::manifest::{read_manifest, write_manifest, InstalledMod as ManifestEntry};
use crate::utils::mods_txt::read_mods_txt;
use crate::utils::paths::{is_valid_palworld_root, GamePaths};
use crate::utils::scan::{scan_pak_dir, scan_ue4ss_dir};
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

#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InstalledModView {
    pub mod_id: u64,
    pub file_id: u64,
    pub name: String,
    pub thumbnail_url: Option<String>,
    pub description: Option<String>,
    pub kind: String,
    pub enabled: bool,
    /// false = found on disk but not in our manifest (installed by Vortex,
    /// dropped in manually, etc.) — we still show it, just without rich
    /// Nexus metadata unless the filename happens to be a numeric mod id.
    pub managed: bool,
}

#[tauri::command]
pub async fn get_installed_mods(
    app: tauri::AppHandle,
    game_root: String,
) -> Result<Vec<InstalledModView>, String> {
    let app_data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let mut manifest = read_manifest(&app_data_dir);
    let paths = GamePaths { root: PathBuf::from(&game_root) };
    let mods_txt_entries = read_mods_txt(&paths.mods_txt());

    let mut results: Vec<InstalledModView> = Vec::new();
    let mut manifest_dirty = false;

    // --- standard pak mods ---
    for pak in scan_pak_dir(&paths.standard_mods()) {
        results.push(resolve_pak_entry(pak, "standard_pak", &mut manifest, &mut manifest_dirty));
    }

    // --- blueprint / logic pak mods ---
    for pak in scan_pak_dir(&paths.logic_mods()) {
        results.push(resolve_pak_entry(pak, "logic_pak", &mut manifest, &mut manifest_dirty));
    }

    // --- ue4ss lua mods (folder-per-mod) ---
    let ue4ss_root = paths.root.join("Pal/Binaries/Win64/ue4ss/Mods");
    for folder_name in scan_ue4ss_dir(&ue4ss_root) {
        let enabled = mods_txt_entries.get(&folder_name).copied().unwrap_or(false);
        match manifest
            .iter()
            .find(|m| m.kind == "ue4ss" && m.ue4ss_mod_name.as_deref() == Some(folder_name.as_str()))
        {
            Some(entry) => results.push(InstalledModView {
                mod_id: entry.mod_id,
                file_id: entry.file_id,
                name: entry.name.clone(),
                thumbnail_url: entry.thumbnail_url.clone(),
                description: entry.description.clone(),
                kind: "ue4ss".to_string(),
                enabled,
                managed: true,
            }),
            None => results.push(InstalledModView {
                mod_id: 0,
                file_id: 0,
                name: folder_name,
                thumbnail_url: None,
                description: None,
                kind: "ue4ss".to_string(),
                enabled,
                managed: false,
            }),
        }
    }

    // --- enrich matched-but-incomplete manifest entries from Nexus, if we have a key ---
    if let Ok(Some(api_key)) = get_stored_api_key() {
        for view in results.iter_mut().filter(|v| v.managed && v.description.is_none() && v.mod_id != 0) {
            if let Ok(info) = nexus_fetch(&api_key, view.mod_id).await {
                view.description = info.summary.clone();
                if view.thumbnail_url.is_none() {
                    view.thumbnail_url = info.picture_url.clone();
                }
                if let Some(entry) = manifest.iter_mut().find(|m| m.mod_id == view.mod_id) {
                    entry.description = view.description.clone();
                    entry.thumbnail_url = view.thumbnail_url.clone();
                    manifest_dirty = true;
                }
            }
        }
    }

    if manifest_dirty {
        let _ = write_manifest(&app_data_dir, &manifest);
    }

    Ok(results)
}

fn resolve_pak_entry(
    pak: crate::utils::scan::ScannedPak,
    kind: &str,
    manifest: &mut Vec<ManifestEntry>,
    _manifest_dirty: &mut bool,
) -> InstalledModView {
    if let Some(mod_id) = pak.mod_id {
        if let Some(entry) = manifest.iter().find(|m| m.mod_id == mod_id && m.kind == kind) {
            return InstalledModView {
                mod_id: entry.mod_id,
                file_id: entry.file_id,
                name: entry.name.clone(),
                thumbnail_url: entry.thumbnail_url.clone(),
                description: entry.description.clone(),
                kind: kind.to_string(),
                enabled: true, // presence in this folder means active
                managed: true,
            };
        }
    }

    InstalledModView {
        mod_id: pak.mod_id.unwrap_or(0),
        file_id: 0,
        name: pak.file_stem,
        thumbnail_url: None,
        description: None,
        kind: kind.to_string(),
        enabled: true,
        managed: false,
    }
}

#[tauri::command]
pub async fn fetch_mod_info(api_key: String, mod_id: u64) -> Result<NexusModInfo, String> {
    nexus_fetch(&api_key, mod_id).await
}

#[tauri::command]
pub async fn get_nexus_user_profile(api_key: String) -> Result<NexusUserProfile, String> {
    nexus_user_profile(&api_key).await
}