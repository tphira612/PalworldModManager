mod installer;
mod utils;
mod commands;
mod api;
mod mods;
mod nexus_auth;
mod protocol;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            protocol::register_nxm_handler(&app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::install_mod,
            commands::validate_game_root,
            commands::get_installed_mods,
            commands::fetch_mod_info,
            commands::get_nexus_user_profile,
            nexus_auth::nexus_login,
            nexus_auth::set_stored_api_key,
            nexus_auth::get_stored_api_key,
            nexus_auth::nexus_logout,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}