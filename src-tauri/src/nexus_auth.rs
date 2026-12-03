use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use serde_json::json;
use tauri::{AppHandle, Emitter};
use tauri_plugin_opener::OpenerExt;
use tokio::time::{timeout, Duration};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use uuid::Uuid;

const KEYRING_SERVICE: &str = "palworld-mod-manager";
const KEYRING_ACCOUNT: &str = "nexus_api_key";

#[derive(thiserror::Error, Debug, Serialize)]
pub enum AuthError {
    #[error("failed to open the browser: {0}")]
    BrowserOpen(String),
    #[error("failed to start the Nexus authentication flow: {0}")]
    AuthStart(String),
    #[error("timed out waiting for Nexus authorization")]
    TimedOut,
    #[error("authorization was cancelled or failed: {0}")]
    AuthFailed(String),
}

/// Starts the Nexus SSO flow so the user can approve the application in the browser
/// and receive an API key through the websocket-based authorization channel.
#[tauri::command]
pub async fn nexus_login(app: AppHandle) -> Result<String, AuthError> {
    let _ = app.emit("nexus-auth-status", "connecting");

    let application_slug = std::env::var("NEXUS_APPLICATION_SLUG")
        .unwrap_or_else(|_| "palworldmodmanager".to_string());
    let uuid = Uuid::new_v4().to_string();

    let auth_url = format!("https://www.nexusmods.com/sso?id={uuid}&application={application_slug}");
    app.opener()
        .open_url(&auth_url, None::<&str>)
        .map_err(|e| AuthError::BrowserOpen(e.to_string()))?;

    let _ = app.emit("nexus-auth-status", "awaiting-browser");

    let (mut socket, _) = connect_async("wss://sso.nexusmods.com")
        .await
        .map_err(|e| AuthError::AuthStart(e.to_string()))?;

    let initial_message = json!({
        "id": uuid,
        "token": null,
        "protocol": 2,
    })
    .to_string();

    socket
        .send(Message::Text(initial_message.into()))
        .await
        .map_err(|e| AuthError::AuthStart(e.to_string()))?;

    let response = timeout(Duration::from_secs(180), async {
        loop {
            let next = socket.next().await;
            let msg = match next {
                Some(Ok(message)) => message,
                Some(Err(err)) => return Err(AuthError::AuthFailed(err.to_string())),
                None => return Err(AuthError::AuthFailed("connection closed".into())),
            };

            match msg {
                Message::Text(text) => {
                    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&text) {
                        if let Some(api_key) = parsed
                            .get("data")
                            .and_then(|data| data.get("api_key"))
                            .and_then(|value| value.as_str())
                        {
                            return Ok(api_key.to_string());
                        }
                    }
                }
                Message::Close(_) => {
                    return Err(AuthError::AuthFailed("connection closed".into()));
                }
                _ => {}
            }
        }
    })
    .await
    .map_err(|_| AuthError::TimedOut)??;

    let _ = app.emit("nexus-auth-status", "connected");
    Ok(response)
}

/// Writes the Nexus API key to the OS keyring. Mod scans read this entry;
/// the settings file alone is not visible to them.
#[tauri::command]
pub fn set_stored_api_key(key: String) -> Result<(), String> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return Err("API key is empty".to_string());
    }
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)
        .map_err(|e| e.to_string())?;
    entry.set_password(trimmed).map_err(|e| e.to_string())
}

/// Reads the stored key back out. Returns Ok(None) if the user hasn't
/// logged in yet rather than erroring, so callers can check auth state
/// without wrapping every call in error handling.
#[tauri::command]
pub fn get_stored_api_key() -> Result<Option<String>, String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)
        .map_err(|e| e.to_string())?;
    match entry.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn nexus_logout() -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)
        .map_err(|e| e.to_string())?;
    match entry.delete_password() {
        Ok(_) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}