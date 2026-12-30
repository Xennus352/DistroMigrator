use std::{
    collections::HashSet,
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
};

use crate::models::BackupDocument;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};

fn is_reserved_windows_name(segment: &str) -> bool {
    let base = segment.split('.').next().unwrap_or(segment);
    matches!(
        base.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn ensure_no_symlink_or_reparse(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|error| format!("Cannot inspect {}: {error}", path.display()))?;
    if meta.file_type().is_symlink() {
        return Err(format!(
            "Refusing to traverse symlink at {}.",
            path.display()
        ));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
            return Err(format!(
                "Refusing to traverse Windows junction/reparse point at {}.",
                path.display()
            ));
        }
    }
    Ok(())
}

fn relative_path(raw: &str) -> Result<PathBuf, String> {
    if raw.is_empty()
        || raw.starts_with("\\\\")
        || raw.starts_with("//")
        || raw.chars().any(|c| c.is_control() || c == '\0')
    {
        return Err(format!("Unsafe configuration path: {raw}"));
    }
    let normalized = raw.replace('\\', "/");
    if normalized.is_empty()
        || normalized.starts_with('/')
        || normalized.contains(':')
        || normalized.split('/').any(|part| {
            part.is_empty()
                || matches!(part, "." | "..")
                || part.ends_with(['.', ' '])
                || is_reserved_windows_name(part)
        })
    {
        return Err(format!("Unsafe configuration path: {raw}"));
    }
    let path = Path::new(&normalized);
    if path
        .components()
        .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(format!("Unsafe configuration path: {raw}"));
    }
    Ok(path.to_path_buf())
}

fn decoded_content(encoding: &str, content: &str, size: u64) -> Result<Vec<u8>, String> {
    let bytes = match encoding {
        "utf-8" => content.as_bytes().to_vec(),
        "base64" => BASE64
            .decode(content)
            .map_err(|_| "Invalid base64 configuration content.".to_string())?,
        _ => return Err("Unknown configuration content encoding.".into()),
    };
    if bytes.len() > 2 * 1024 * 1024 || bytes.len() as u64 != size {
        return Err("Configuration content size does not match the backup.".into());
    }
    Ok(bytes)
}

pub fn extract_to_staging(document: &BackupDocument, destination: &str) -> Result<String, String> {
    if document.metadata.application != "DistroMigrator"
        || !matches!(document.metadata.schema_version, 1 | 2)
    {
        return Err("The configuration data is not from a supported DistroMigrator backup.".into());
    }
    if destination.starts_with("\\\\") || destination.starts_with("//") {
        return Err(
            "Network UNC and device paths are not allowed as extraction destinations.".into(),
        );
    }
    ensure_no_symlink_or_reparse(Path::new(destination))?;
    let root = fs::canonicalize(destination)
        .map_err(|error| format!("Cannot open destination: {error}"))?;
    if !root.is_dir() {
        return Err("Choose an existing destination folder.".into());
    }

    // Validate everything before creating a single file.
    let mut files = Vec::new();
    let mut seen = HashSet::new();
    let mut total = 0usize;
    for backup in &document.dotfiles {
        for entry in &backup.entries {
            let relative = relative_path(&entry.path)?;
            if !seen.insert(relative.clone()) {
                return Err("The backup contains duplicate configuration paths.".into());
            }
            let bytes = decoded_content(&entry.encoding, &entry.content, entry.size)?;
            total = total
                .checked_add(bytes.len())
                .ok_or("Configuration data is too large.")?;
            if total > 16 * 1024 * 1024 || files.len() >= 500 {
                return Err("Configuration data exceeds the extraction limit.".into());
            }
            files.push((relative, bytes));
        }
    }
    for (path, _) in &files {
        if path.ancestors().skip(1).any(|parent| seen.contains(parent))
            || seen
                .iter()
                .any(|existing: &PathBuf| existing != path && existing.starts_with(path))
        {
            return Err("The backup contains a file and a nested path with the same name.".into());
        }
    }
    if files.is_empty() {
        return Err("This backup contains no configuration files to extract.".into());
    }

    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let staging = root.join(format!("DistroMigrator-config-{nonce}"));
    fs::create_dir(&staging).map_err(|error| format!("Cannot create staging folder: {error}"))?;
    let marker = staging.join(".incomplete");
    fs::write(
        &marker,
        "Extraction interrupted or unfinished. Review this folder before use.\n",
    )
    .map_err(|error| format!("Cannot mark staging folder {}: {error}", staging.display()))?;
    #[cfg(unix)]
    fs::set_permissions(
        &staging,
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .map_err(|error| {
        format!(
            "Cannot protect staging folder {}: {error}",
            staging.display()
        )
    })?;

    for (relative, bytes) in files {
        let path = staging.join(relative);
        let parent = path.parent().ok_or("Invalid extraction path.")?;
        fs::create_dir_all(parent)
            .map_err(|error| format!("Cannot create {}: {error}", parent.display()))?;
        let canonical_parent = fs::canonicalize(parent).map_err(|error| error.to_string())?;
        if !canonical_parent.starts_with(&staging) {
            return Err("Extraction escaped the staging folder.".into());
        }
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&path)
            .map_err(|error| format!("Cannot create {}: {error}", path.display()))?;
        file.write_all(&bytes)
            .and_then(|_| file.sync_all())
            .map_err(|error| format!("Cannot write {}: {error}", path.display()))?;
    }
    fs::remove_file(&marker).map_err(|error| format!("Cannot finalize extraction: {error}"))?;
    Ok(staging.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::{decoded_content, relative_path};
    use crate::models::{BackupDocument, BackupMetadata, DotfileBackup, DotfileEntry, SystemInfo};
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn rejects_traversal_and_invalid_content() {
        for path in [
            "../escape",
            "a/../b",
            "/etc/passwd",
            "C:\\Windows\\file",
            "a\\..\\b",
            "\\\\server\\share\\file",
            "//server/share/file",
            "folder/CON.txt",
            "folder/NUL",
            "bad\0path",
        ] {
            assert!(relative_path(path).is_err(), "{path}");
        }
        assert_eq!(
            relative_path(".config/app/settings.json")
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/"),
            ".config/app/settings.json"
        );
        assert!(decoded_content("base64", "%%%", 2).is_err());
        assert!(decoded_content("utf-8", "abc", 2).is_err());
        assert!(relative_path("a//b").is_err());
    }

    #[test]
    fn extraction_uses_a_new_staging_folder_and_marks_completion() {
        let destination = std::env::temp_dir().join(format!(
            "distromigrator-config-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&destination).unwrap();
        let unicode_content = "grüße 🌿";
        let large_content = "x".repeat(1024 * 1024);
        let document = BackupDocument {
            metadata: BackupMetadata {
                schema_version: 2,
                exported_at: String::new(),
                application: "DistroMigrator".into(),
                source_system: SystemInfo {
                    os: "Linux".into(),
                    os_name: "Linux".into(),
                    architecture: "x86_64".into(),
                    distro: None,
                    package_managers: vec![],
                    tools: vec![],
                    detected_at: String::new(),
                },
            },
            package_groups: vec![],
            tools: vec![],
            dotfiles: vec![DotfileBackup {
                source_path: "/home/test/.config/app".into(),
                entries: vec![
                    DotfileEntry {
                        path: ".config/app with spaces/設定.json".into(),
                        content: unicode_content.into(),
                        encoding: "utf-8".into(),
                        size: unicode_content.len() as u64,
                    },
                    DotfileEntry {
                        path: ".config/app with spaces/large.txt".into(),
                        size: large_content.len() as u64,
                        content: large_content.clone(),
                        encoding: "utf-8".into(),
                    },
                ],
            }],
        };
        let first = super::extract_to_staging(&document, destination.to_str().unwrap()).unwrap();
        let unicode_path = std::path::Path::new(&first).join(".config/app with spaces/設定.json");
        let restored_unicode = std::fs::read_to_string(&unicode_path).unwrap();
        assert_eq!(restored_unicode, unicode_content);
        assert_eq!(
            crate::integrity::sha256_hex(restored_unicode.as_bytes()),
            crate::integrity::sha256_hex(unicode_content.as_bytes())
        );
        assert_eq!(
            std::fs::read_to_string(
                std::path::Path::new(&first).join(".config/app with spaces/large.txt")
            )
            .unwrap(),
            large_content
        );
        #[cfg(unix)]
        assert_eq!(
            std::fs::metadata(unicode_path)
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        assert!(!std::path::Path::new(&first).join(".incomplete").exists());
        let second = super::extract_to_staging(&document, destination.to_str().unwrap()).unwrap();
        assert_ne!(first, second);
        std::fs::remove_dir_all(destination).unwrap();
    }
}
