//! Tauri commands called from the UI. Thin wrappers around `Core`.
//! All are async so blocking work (killing processes) never freezes the window.

use crate::binaries;
use crate::bridge;
use crate::proc;
use crate::updater;
use crate::queue::{Core, Item};
use crate::settings::{Preset, Settings};
use serde::Serialize;
use std::sync::Arc;
use tauri::{Manager, State};
use tauri_plugin_opener::OpenerExt;

type CoreState<'a> = State<'a, Arc<Core>>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    items: Vec<Item>,
    settings: Settings,
    binaries_ready: bool,
}

#[tauri::command]
pub async fn get_snapshot(core: CoreState<'_>) -> Result<Snapshot, String> {
    Ok(Snapshot {
        items: core.items(),
        settings: core.settings(),
        binaries_ready: core.binaries_ready(),
    })
}

#[tauri::command]
pub async fn add_urls(
    core: CoreState<'_>,
    urls: Vec<String>,
    folder: String,
    preset: Preset,
) -> Result<(), String> {
    core.inner().add_urls(urls, folder, preset);
    Ok(())
}

#[tauri::command]
pub async fn remove_items(core: CoreState<'_>, ids: Vec<String>) -> Result<(), String> {
    core.inner().remove(&ids);
    Ok(())
}

#[tauri::command]
pub async fn clear_finished(core: CoreState<'_>) -> Result<(), String> {
    core.clear_finished();
    Ok(())
}

#[tauri::command]
pub async fn reorder(core: CoreState<'_>, ids: Vec<String>) -> Result<(), String> {
    core.inner().reorder(&ids);
    Ok(())
}

#[tauri::command]
pub async fn start_items(core: CoreState<'_>, ids: Vec<String>) -> Result<(), String> {
    core.inner().start(&ids);
    Ok(())
}

#[tauri::command]
pub async fn pause_items(core: CoreState<'_>, ids: Vec<String>) -> Result<(), String> {
    core.pause(&ids);
    Ok(())
}

#[tauri::command]
pub async fn start_all(core: CoreState<'_>) -> Result<(), String> {
    core.inner().start_all();
    Ok(())
}

#[tauri::command]
pub async fn pause_all(core: CoreState<'_>) -> Result<(), String> {
    core.pause_all();
    Ok(())
}

#[tauri::command]
pub async fn save_settings(core: CoreState<'_>, settings: Settings) -> Result<Settings, String> {
    Ok(core.inner().save_settings(settings))
}

#[tauri::command]
pub async fn install_binaries(core: CoreState<'_>) -> Result<(), String> {
    binaries::install(core.inner().clone()).await?;
    updater::refresh_installed(core.inner()).await;
    Ok(())
}

#[tauri::command]
pub async fn get_update_status(core: CoreState<'_>) -> Result<updater::Status, String> {
    Ok(core.updates.status())
}

#[tauri::command]
pub async fn check_updates(core: CoreState<'_>) -> Result<updater::Status, String> {
    updater::check(core.inner()).await
}

/// Updates "yt-dlp" or "ffmpeg". Fails with "busy" while downloads run,
/// because Windows locks a running exe.
#[tauri::command]
pub async fn update_lib(core: CoreState<'_>, target: String) -> Result<updater::Status, String> {
    updater::update_lib(core.inner(), &target).await
}

#[tauri::command]
pub async fn download_app_update(core: CoreState<'_>) -> Result<updater::Status, String> {
    updater::download_app(core.inner()).await
}

/// Starts the downloaded installer and closes the app.
#[tauri::command]
pub async fn install_app_update(core: CoreState<'_>) -> Result<(), String> {
    updater::install_app(core.inner())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeInfo {
    port: u16,
    running: bool,
    error: Option<String>,
    /// Sites with a login saved from the browser.
    saved_logins: Vec<&'static str>,
}

#[tauri::command]
pub async fn bridge_info(core: CoreState<'_>) -> Result<BridgeInfo, String> {
    Ok(BridgeInfo {
        port: bridge::PORT,
        running: core.bridge.running(),
        error: core.bridge.error(),
        saved_logins: core.jar.saved(),
    })
}

/// Replaces the pairing token; the extension must be paired again.
#[tauri::command]
pub async fn new_bridge_token(core: CoreState<'_>) -> Result<Settings, String> {
    Ok(core.inner().new_bridge_token())
}

#[tauri::command]
pub async fn forget_browser_logins(core: CoreState<'_>) -> Result<(), String> {
    core.jar.forget();
    Ok(())
}

/// Opens the folder with the browser extension, for "Load unpacked".
#[tauri::command]
pub async fn open_extension_folder(core: CoreState<'_>) -> Result<(), String> {
    let dir = core
        .app
        .path()
        .resource_dir()
        .map_err(|e| e.to_string())?
        .join("extension");
    if !dir.is_dir() {
        return Err(format!("not found: {}", dir.display()));
    }
    core.app
        .opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_folder(core: CoreState<'_>, path: String) -> Result<(), String> {
    core.app
        .opener()
        .open_path(path, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn reveal_file(core: CoreState<'_>, path: String) -> Result<(), String> {
    core.app
        .opener()
        .reveal_item_in_dir(path)
        .map_err(|e| e.to_string())
}

/// Free bytes on the drive that holds `path`, or `None` when it cannot be read.
#[tauri::command]
pub async fn free_space(path: String) -> Result<Option<u64>, String> {
    Ok(proc::free_space(std::path::Path::new(&path)))
}
