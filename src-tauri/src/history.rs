use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::markdown::{parse_backup_markdown, replace_file};

const HISTORY_DIRECTORY: &str = "backup-history";
const MAX_HISTORY_ENTRIES: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupHistoryEntry {
    pub id: String,
    pub path: String,
    pub saved_at: String,
    pub package_count: usize,
    pub configuration_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupVerification {
    pub verified: bool,
    pub schema_version: u32,
    pub package_count: usize,
    pub configuration_count: usize,
    pub message: String,
}

fn history_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|directory| directory.join(HISTORY_DIRECTORY))
        .map_err(|error| format!("Could not locate DistroMigrator app data: {error}"))
}

pub fn list(app: &AppHandle) -> Result<Vec<BackupHistoryEntry>, String> {
    let directory = history_path(app)?;
    let files = match fs::read_dir(directory) {
        Ok(files) => files,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("Could not read backup history: {error}")),
    };
    let mut entries = Vec::new();
    for item in files {
        let item = item.map_err(|error| format!("Could not read backup history entry: {error}"))?;
        if item
            .path()
            .extension()
            .and_then(|extension| extension.to_str())
            != Some("json")
        {
            continue;
        }
        let bytes = fs::read(item.path())
            .map_err(|error| format!("Could not read backup history entry: {error}"))?;
        let entry: BackupHistoryEntry = serde_json::from_slice(&bytes).map_err(|error| {
            format!("Backup history entry is damaged and was not changed: {error}")
        })?;
        entries.push(entry);
    }
    entries.sort_by(|left, right| right.saved_at.cmp(&left.saved_at));
    let mut seen = HashSet::new();
    entries.retain(|entry| seen.insert(entry.path.clone()));
    Ok(entries)
}

pub fn record(
    app: &AppHandle,
    entry: BackupHistoryEntry,
) -> Result<Vec<BackupHistoryEntry>, String> {
    let directory = history_path(app)?;
    fs::create_dir_all(&directory)
        .map_err(|error| format!("Could not create the app data directory: {error}"))?;
    let mut entry = entry;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| format!("Could not prepare history entry: {error}"))?
        .as_nanos();
    entry.id = format!("{nonce}-{}", std::process::id());
    let path = directory.join(format!("{}.json", entry.id));
    let temporary = directory.join(format!(".{}.tmp", entry.id));
    let bytes = serde_json::to_vec_pretty(&entry)
        .map_err(|error| format!("Could not encode backup history: {error}"))?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|error| format!("Could not create backup history entry: {error}"))?;
    use std::io::Write;
    let write_result = file.write_all(&bytes).and_then(|()| file.sync_all());
    drop(file);
    let write_result = write_result.and_then(|()| replace_file(&temporary, &path));
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary);
        return Err(format!("Could not save backup history entry: {error}"));
    }

    let mut entries = list(app)?;
    for old in entries
        .iter()
        .filter(|existing| existing.path == entry.path && existing.id != entry.id)
    {
        let old_path = directory.join(format!("{}.json", old.id));
        fs::remove_file(old_path)
            .map_err(|error| format!("Could not replace backup history entry: {error}"))?;
    }
    entries = list(app)?;
    for old in entries.iter().skip(MAX_HISTORY_ENTRIES) {
        let old_path = directory.join(format!("{}.json", old.id));
        fs::remove_file(old_path)
            .map_err(|error| format!("Could not trim old backup history: {error}"))?;
    }
    list(app)
}

pub fn verify(path: &str) -> Result<BackupVerification, String> {
    let content =
        fs::read_to_string(path).map_err(|error| format!("Could not read backup file: {error}"))?;
    let document = parse_backup_markdown(&content)
        .map_err(|error| format!("Backup validation failed: {error}"))?;
    Ok(BackupVerification {
        verified: document.metadata.schema_version >= 2,
        schema_version: document.metadata.schema_version,
        package_count: document
            .package_groups
            .iter()
            .map(|group| group.packages.len())
            .sum(),
        configuration_count: document
            .dotfiles
            .iter()
            .map(|backup| backup.entries.len())
            .sum(),
        message: if document.metadata.schema_version >= 2 {
            "Backup structure and integrity digest verified.".into()
        } else {
            "Legacy backup structure is valid; this format has no integrity digest.".into()
        },
    })
}

pub fn write_activity_log(path: &str, content: &str) -> Result<String, String> {
    let target = std::path::Path::new(path);
    if target.extension().and_then(|extension| extension.to_str()) != Some("md") {
        return Err("Activity logs must use the `.md` extension.".into());
    }
    if content.len() > 1024 * 1024 {
        return Err("The activity log exceeds the 1 MB export limit.".into());
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| format!("Could not prepare activity log filename: {error}"))?
        .as_nanos();
    let temporary = target.with_extension(format!("md.tmp-{}-{nonce}", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|error| format!("Could not create activity log: {error}"))?;
    use std::io::Write;
    let result = file
        .write_all(content.as_bytes())
        .and_then(|()| file.sync_all());
    drop(file);
    let result = result.and_then(|()| replace_file(&temporary, target));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result.map_err(|error| format!("Could not save activity log: {error}"))?;
    Ok(target.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::{verify, write_activity_log};
    use crate::{
        markdown::build_backup_markdown,
        models::{PackageRecord, ScanResult, SystemInfo},
    };

    fn backup_fixture() -> String {
        build_backup_markdown(&ScanResult {
            system: SystemInfo {
                os: "Linux".into(),
                os_name: "Linux test".into(),
                architecture: "x86_64".into(),
                distro: None,
                package_managers: vec![],
                tools: vec![],
                detected_at: "2026-12-27".into(),
            },
            packages: vec![PackageRecord {
                name: "git".into(),
                version: "".into(),
                manager: "pacman".into(),
                explicitly_installed: true,
            }],
            dotfiles: vec![],
            warnings: vec![],
        })
    }

    #[test]
    fn backup_verification_checks_file_integrity_and_missing_files() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "distromigrator-verify-{}-{nonce}.md",
            std::process::id()
        ));
        let path = path.to_string_lossy().into_owned();
        let missing = format!("{path}.missing");
        assert!(verify(&missing).is_err());

        crate::markdown::write_backup_file(&path, &backup_fixture()).unwrap();
        let result = verify(&path).unwrap();
        assert!(result.verified);
        assert_eq!(result.schema_version, 2);
        assert_eq!(result.package_count, 1);

        let corrupted = std::fs::read_to_string(&path)
            .unwrap()
            .replace("\"name\": \"git\"", "\"name\": \"curl\"");
        std::fs::write(&path, corrupted).unwrap();
        assert!(verify(&path).unwrap_err().contains("integrity"));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn activity_log_replaces_an_existing_markdown_file() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "distromigrator-activity-{}-{nonce}.md",
            std::process::id()
        ));
        let path = path.to_string_lossy().into_owned();

        write_activity_log(&path, "first export").unwrap();
        write_activity_log(&path, "second export").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "second export");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn activity_log_requires_markdown_extension() {
        assert!(write_activity_log("not-a-markdown.log", "event").is_err());
    }
}
