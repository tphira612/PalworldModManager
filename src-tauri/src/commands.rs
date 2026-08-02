use crate::utils::paths::is_valid_palworld_root;
use std::path::PathBuf;

#[tauri::command]
pub fn validate_game_root(path: String) -> Result<bool, String> {
    let p = PathBuf::from(path);
    Ok(is_valid_palworld_root(&p))
}

#[tauri::command]
pub fn install_mod(mod_id: u64, file_id: u64) -> Result<String, String> {
    // Placeholder until the planner/deploy modules are built out
    Ok(format!("Would install mod {} file {}", mod_id, file_id))
}