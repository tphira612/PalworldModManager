use crate::commands::install_mod;

pub async fn download_and_install_mod_file(
    _game_domain: &str,
    mod_id: u64,
    file_id: u64,
    _key: Option<&str>,
) -> Result<String, String> {
    install_mod(mod_id, file_id)
}
