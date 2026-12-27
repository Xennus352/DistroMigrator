use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::{Error as UpdaterError, Update, UpdaterExt};

#[derive(Default)]
pub struct UpdateSession(Mutex<PendingUpdate>);

#[derive(Default)]
struct PendingUpdate {
    update: Option<Update>,
    bytes: Option<Vec<u8>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    version: String,
    notes: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DownloadProgress {
    downloaded: u64,
    total: Option<u64>,
}

#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    session: State<'_, UpdateSession>,
) -> Result<Option<UpdateInfo>, String> {
    let result = app
        .updater()
        .map_err(|error| error.to_string())?
        .check()
        .await
        .map_err(|error| match error {
            UpdaterError::ReleaseNotFound => "UPDATE_FEED_UNAVAILABLE".to_string(),
            other => other.to_string(),
        })?;
    let mut pending = session.0.lock().map_err(|error| error.to_string())?;
    pending.bytes = None;
    pending.update = result;
    Ok(pending.update.as_ref().map(|update| UpdateInfo {
        version: update.version.clone(),
        notes: update.body.clone(),
    }))
}

#[tauri::command]
pub async fn download_update(
    app: AppHandle,
    session: State<'_, UpdateSession>,
) -> Result<(), String> {
    let update = {
        let mut pending = session.0.lock().map_err(|error| error.to_string())?;
        pending
            .update
            .take()
            .ok_or("No update has been found. Check again first.")?
    };
    let mut downloaded = 0u64;
    let emitter = app.clone();
    let result = update
        .download(
            move |chunk, total| {
                downloaded += chunk as u64;
                let _ = emitter.emit(
                    "update-download-progress",
                    DownloadProgress { downloaded, total },
                );
            },
            || {},
        )
        .await;
    let mut pending = session.0.lock().map_err(|error| error.to_string())?;
    pending.update = Some(update);
    pending.bytes = Some(result.map_err(|error| error.to_string())?);
    Ok(())
}

#[tauri::command]
pub async fn restart_to_update(
    app: AppHandle,
    session: State<'_, UpdateSession>,
) -> Result<(), String> {
    let (update, bytes) = {
        let mut pending = session.0.lock().map_err(|error| error.to_string())?;
        (
            pending.update.take().ok_or("No update is ready.")?,
            pending.bytes.take().ok_or("Download the update first.")?,
        )
    };
    tokio::task::spawn_blocking(move || update.install(bytes).map_err(|error| error.to_string()))
        .await
        .map_err(|error| error.to_string())??;
    app.restart();
}
