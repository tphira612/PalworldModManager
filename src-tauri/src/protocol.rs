use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_deep_link::DeepLinkExt;
use url::Url;

#[derive(Serialize, Clone)]
pub struct NxmPayload {
    pub game_domain: String,
    pub mod_id: u64,
    pub file_id: u64,
    pub key: Option<String>,
    pub expires: Option<i64>,
}

#[derive(thiserror::Error, Debug)]
pub enum NxmParseError {
    #[error("invalid nxm url: {0}")]
    InvalidUrl(String),
    #[error("missing required path segment")]
    MissingSegment,
    #[error("non-numeric mod/file id")]
    InvalidId,
}

/// nxm URLs look like:
/// nxm://palworld/mods/123/files/456?key=abcdef&expires=1234567890
fn parse_nxm_url(raw: &str) -> Result<NxmPayload, NxmParseError> {
    let url = Url::parse(raw).map_err(|e| NxmParseError::InvalidUrl(e.to_string()))?;

    let segments: Vec<&str> = url
        .path_segments()
        .ok_or(NxmParseError::MissingSegment)?
        .collect();

    // host() gives the game domain for nxm://<game>/mods/<id>/files/<id>
    let game_domain = url
        .host_str()
        .ok_or(NxmParseError::MissingSegment)?
        .to_string();

    let mod_id = segments
        .iter()
        .position(|s| *s == "mods")
        .and_then(|i| segments.get(i + 1))
        .ok_or(NxmParseError::MissingSegment)?
        .parse::<u64>()
        .map_err(|_| NxmParseError::InvalidId)?;

    let file_id = segments
        .iter()
        .position(|s| *s == "files")
        .and_then(|i| segments.get(i + 1))
        .ok_or(NxmParseError::MissingSegment)?
        .parse::<u64>()
        .map_err(|_| NxmParseError::InvalidId)?;

    let query: std::collections::HashMap<_, _> = url.query_pairs().collect();
    let key = query.get("key").map(|v| v.to_string());
    let expires = query.get("expires").and_then(|v| v.parse::<i64>().ok());

    Ok(NxmPayload { game_domain, mod_id, file_id, key, expires })
}

/// Registers the deep-link listener. Call this once during app setup.
/// Fires the existing download pipeline and emits toast-driving events —
/// it does NOT duplicate download logic, it's a thin adapter in front of
/// whatever `download_and_install_mod_file` already does.
pub fn register_nxm_handler(app: &AppHandle) {
    let app_handle = app.clone();

    app.deep_link().on_open_url(move |event| {
        for url in event.urls() {
            let raw = url.to_string();
            let app_handle = app_handle.clone();

            tauri::async_runtime::spawn(async move {
                match parse_nxm_url(&raw) {
                    Ok(payload) => {
                        let _ = app_handle.emit("nxm-download-started", &payload);
                        handle_nxm_download(&app_handle, payload).await;
                    }
                    Err(e) => {
                        let _ = app_handle.emit(
                            "nxm-download-error",
                            format!("Could not parse download link: {e}"),
                        );
                    }
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::parse_nxm_url;

    #[test]
    fn parses_nxm_payload() {
        let payload = parse_nxm_url("nxm://palworld/mods/123/files/456?key=abcdef&expires=1234567890")
            .expect("valid nxm url should parse");

        assert_eq!(payload.game_domain, "palworld");
        assert_eq!(payload.mod_id, 123);
        assert_eq!(payload.file_id, 456);
        assert_eq!(payload.key.as_deref(), Some("abcdef"));
        assert_eq!(payload.expires, Some(1234567890));
    }
}

async fn handle_nxm_download(app: &AppHandle, payload: NxmPayload) {
    // Wire this to whatever your existing pipeline is actually called —
    // this is the one integration point, everything else here is new.
    match crate::mods::download_and_install_mod_file(
        &payload.game_domain,
        payload.mod_id,
        payload.file_id,
        payload.key.as_deref(),
    )
    .await
    {
        Ok(installed_mod_name) => {
            let _ = app.emit("nxm-download-complete", installed_mod_name);
        }
        Err(e) => {
            let _ = app.emit("nxm-download-error", e.to_string());
        }
    }
}