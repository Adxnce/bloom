//! Offline build: the auto-updater is removed so Bloom never contacts GitHub
//! (or any other host) to look for new releases. The Tauri commands keep their
//! original names and return types so the frontend works unchanged; they just
//! always report "no update available". Update manually by pulling the fork
//! and rebuilding.

use serde::Serialize;
use tauri::{AppHandle, Emitter};

#[derive(Clone, Default, Serialize)]
pub struct UpdateCheckResult {
    pub available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// No-op: kept so `main.rs` does not need to change its startup sequence.
pub async fn run_startup_check(_app: AppHandle) {}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle, _force: bool) -> Result<UpdateCheckResult, String> {
    let result = UpdateCheckResult::default();
    // The UI listens for this event to clear its "checking…" state.
    let _ = app.emit("update-available", &result);
    Ok(result)
}

#[tauri::command]
pub async fn install_update(_app: AppHandle) -> Result<(), String> {
    Err("Updates are disabled in this offline build. Rebuild from source to update.".into())
}

#[tauri::command]
pub fn get_update_state(_app: AppHandle) -> UpdateCheckResult {
    UpdateCheckResult::default()
}
