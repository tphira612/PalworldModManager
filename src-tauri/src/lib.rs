mod installer;
mod utils;
mod commands;
mod api;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::install_mod,
            commands::validate_game_root,
            commands::get_installed_mods,
            commands::fetch_mod_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}