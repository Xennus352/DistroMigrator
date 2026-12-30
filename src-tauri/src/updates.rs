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

fn parse_semver_triplet(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches('v');
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn is_strictly_newer(candidate: &str, current: &str) -> bool {
    match (
        parse_semver_triplet(candidate),
        parse_semver_triplet(current),
    ) {
        (Some(next), Some(curr)) => next > curr,
        _ => false,
    }
}

#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    session: State<'_, UpdateSession>,
) -> Result<Option<UpdateInfo>, String> {
    let current_version = app.package_info().version.to_string();
    let result = app
        .updater()
        .map_err(|error| error.to_string())?
        .check()
        .await
        .map_err(|error| match error {
            UpdaterError::ReleaseNotFound => "UPDATE_FEED_UNAVAILABLE".to_string(),
            other => other.to_string(),
        })?;
    let verified_update = match result {
        Some(update) if is_strictly_newer(&update.version, &current_version) => Some(update),
        Some(update) => {
            return Err(format!(
                "Rejected update v{} because it is not newer than installed v{current_version}.",
                update.version
            ));
        }
        None => None,
    };
    let mut pending = session.0.lock().map_err(|error| error.to_string())?;
    pending.bytes = None;
    pending.update = verified_update;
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
    let current_version = app.package_info().version.to_string();
    let (update, bytes) = {
        let mut pending = session.0.lock().map_err(|error| error.to_string())?;
        (
            pending.update.take().ok_or("No update is ready.")?,
            pending.bytes.take().ok_or("Download the update first.")?,
        )
    };
    if !is_strictly_newer(&update.version, &current_version) {
        return Err(format!(
            "Blocked potential downgrade to v{} from v{current_version}.",
            update.version
        ));
    }
    tokio::task::spawn_blocking(move || update.install(bytes).map_err(|error| error.to_string()))
        .await
        .map_err(|error| error.to_string())??;
    app.restart();
}

#[cfg(test)]
mod tests {
    use super::is_strictly_newer;

    #[test]
    fn anti_downgrade_rejects_equal_or_older_versions() {
        assert!(is_strictly_newer("0.3.4", "0.3.3"));
        assert!(is_strictly_newer("1.0.0", "0.9.9"));
        assert!(!is_strictly_newer("0.3.3", "0.3.3"));
        assert!(!is_strictly_newer("0.3.2", "0.3.3"));
        assert!(!is_strictly_newer("invalid", "0.3.3"));
    }
}
