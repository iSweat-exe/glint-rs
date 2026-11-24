//! Auto-update: checks the release feed (`plugins.updater.endpoints` in
//! tauri.conf.json, a signed `latest.json`), downloads the NSIS installer,
//! verifies its signature against the public key in the config, and installs.
//!
//! The installer replaces the running app and starts it again, so before it
//! runs we restore the Windows taskbar and release the shell state exactly as
//! on a normal quit.

use serde::Serialize;
use tauri::AppHandle;
use tauri::ipc::Channel;
use tauri_plugin_updater::UpdaterExt;

use crate::shell;

#[derive(Serialize, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub current: String,
    pub notes: Option<String>,
    pub date: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Progress {
    Started { total: Option<u64> },
    Chunk { downloaded: u64, total: Option<u64> },
    Installing,
}

fn updater(app: &AppHandle) -> Result<tauri_plugin_updater::Updater, String> {
    app.updater_builder()
        .on_before_exit(shell::cleanup)
        .build()
        .map_err(|e| e.to_string())
}

/// `None` when this is the latest version.
#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    let current = app.package_info().version.to_string();
    let found = updater(&app)?.check().await.map_err(|e| e.to_string())?;
    Ok(found.map(|u| UpdateInfo {
        version: u.version.clone(),
        current,
        notes: u.body.clone(),
        date: u.date.map(|d| d.to_string()),
    }))
}

/// Downloads, verifies and installs the latest version, then the installer
/// restarts the app. Progress is streamed to the UI.
#[tauri::command]
pub async fn update_install(app: AppHandle, on_progress: Channel<Progress>) -> Result<(), String> {
    let Some(update) = updater(&app)?.check().await.map_err(|e| e.to_string())? else {
        return Err("already up to date".into());
    };
    let mut downloaded = 0u64;
    let mut started = false;
    let progress = on_progress.clone();
    update
        .download_and_install(
            move |chunk, total| {
                if !started {
                    started = true;
                    let _ = progress.send(Progress::Started { total });
                }
                downloaded += chunk as u64;
                let _ = progress.send(Progress::Chunk { downloaded, total });
            },
            move || {
                let _ = on_progress.send(Progress::Installing);
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    // Platforms where the installer doesn't take over: restart ourselves.
    shell::cleanup();
    app.restart();
}
