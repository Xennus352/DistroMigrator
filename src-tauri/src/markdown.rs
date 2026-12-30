use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::Write,
};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use chrono::Utc;
use serde_json::Value;

use crate::models::{
    BackupDocument, BackupMetadata, BackupPackageGroup, DotfileBackup, PackageRecord, ScanResult,
    ToolInfo,
};

const METADATA_MARKER: &str = "distro-migrator:metadata";
const PACKAGES_MARKER: &str = "distro-migrator:packages";
const TOOLS_MARKER: &str = "distro-migrator:tools";
const DOTFILES_MARKER: &str = "distro-migrator:dotfiles";
const INTEGRITY_MARKER: &str = "distro-migrator:integrity";
const MAX_BACKUP_BYTES: usize = 16 * 1024 * 1024;

fn digest_payloads(payloads: &[&str]) -> String {
    let mut bytes = Vec::new();
    for payload in payloads {
        bytes.extend_from_slice(payload.as_bytes());
        bytes.push(b'\n');
    }
    crate::integrity::sha256_hex(&bytes)
}

fn json_block(marker: &str, value: &impl serde::Serialize) -> String {
    let payload = serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".into());
    format!("<!-- {marker}\n{payload}\n-->")
}

fn group_packages(packages: &[PackageRecord]) -> Vec<BackupPackageGroup> {
    let mut groups = BTreeMap::<String, Vec<PackageRecord>>::new();
    for package in packages {
        groups
            .entry(package.manager.clone())
            .or_default()
            .push(package.clone());
    }
    groups
        .into_iter()
        .map(|(manager, packages)| BackupPackageGroup { manager, packages })
        .collect()
}

fn human_package_lines(groups: &[BackupPackageGroup]) -> String {
    if groups.is_empty() {
        return "_No explicitly installed packages were detected._".into();
    }

    groups
        .iter()
        .map(|group| {
            let mut section = format!(
                "### {}\n\n| Package | Version |\n| --- | --- |\n",
                group.manager
            );
            for package in &group.packages {
                let name = package.name.replace("<!--", "&lt;!--").replace('|', "\\|");
                let ver = if package.version.trim().is_empty() {
                    "—".to_string()
                } else {
                    package
                        .version
                        .replace("<!--", "&lt;!--")
                        .replace('|', "\\|")
                };
                section.push_str(&format!("| {name} | {ver} |\n"));
            }
            section
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn build_backup_markdown(scan: &ScanResult) -> String {
    let metadata = BackupMetadata {
        schema_version: 2,
        exported_at: Utc::now().to_rfc3339(),
        source_system: scan.system.clone(),
        application: "DistroMigrator".into(),
    };
    let groups = group_packages(&scan.packages);
    let tools = scan
        .system
        .tools
        .iter()
        .filter(|tool| !tool.version.is_empty())
        .cloned()
        .collect::<Vec<_>>();

    let mut output = String::new();
    output.push_str("# DistroMigrator backup\n\n");
    output.push_str("A portable snapshot of explicitly installed software, detected toolchains, and selected configuration files.\n\n");
    output.push_str("> The machine-readable blocks are the source of truth for restore. Re-export the backup after changing an inventory block so its integrity digest stays valid.\n\n");
    output.push_str(&json_block(METADATA_MARKER, &metadata));
    output.push_str("\n\n## System packages\n\n");
    output.push_str(&human_package_lines(&groups));
    output.push('\n');
    output.push_str(&json_block(PACKAGES_MARKER, &groups));
    output.push_str("\n\n## Detected toolchains\n\n");
    if tools.is_empty() {
        output.push_str("_No versioned command-line tools were detected._\n");
    } else {
        output.push_str("| Tool | Version |\n| --- | --- |\n");
        for tool in &tools {
            output.push_str(&format!(
                "| {} | {} |\n",
                tool.name,
                tool.version.replace('|', "\\|")
            ));
        }
    }
    output.push('\n');
    output.push_str(&json_block(TOOLS_MARKER, &tools));
    output.push_str("\n\n## Selected configuration files\n\n");
    if scan.dotfiles.is_empty() {
        output.push_str("_No configuration paths were selected._\n");
    } else {
        for backup in &scan.dotfiles {
            output.push_str(&format!(
                "### `{}`\n\n",
                backup.source_path.replace("<!--", "&lt;!--")
            ));
            for entry in &backup.entries {
                output.push_str(&format!(
                    "- `{}` ({}, {} bytes)\n",
                    entry.path.replace("<!--", "&lt;!--"),
                    entry.encoding,
                    entry.size
                ));
            }
            output.push('\n');
        }
    }
    output.push_str(&json_block(DOTFILES_MARKER, &scan.dotfiles));
    let payloads = [
        serde_json::to_string_pretty(&metadata).unwrap_or_else(|_| "{}".into()),
        serde_json::to_string_pretty(&groups).unwrap_or_else(|_| "{}".into()),
        serde_json::to_string_pretty(&tools).unwrap_or_else(|_| "{}".into()),
        serde_json::to_string_pretty(&scan.dotfiles).unwrap_or_else(|_| "{}".into()),
    ];
    let payload_refs = payloads.iter().map(String::as_str).collect::<Vec<_>>();
    output.push_str("\n\n");
    output.push_str(&json_block(
        INTEGRITY_MARKER,
        &digest_payloads(&payload_refs),
    ));
    output.push_str("\n\n---\n\nMade with DistroMigrator. Keep this file somewhere safe; it may contain sensitive configuration values.\n");
    output
}

fn extract_payload<'a>(content: &'a str, marker: &str) -> Result<&'a str, String> {
    let count = content.matches(&format!("<!-- {marker}\n")).count();
    if count == 0 {
        return Err(format!("The backup is missing its `{marker}` block."));
    }
    if count > 1 {
        return Err(format!(
            "The backup must contain exactly one `{marker}` block."
        ));
    }
    let start = content
        .find(&format!("<!-- {marker}\n"))
        .ok_or_else(|| format!("The backup is missing its `{marker}` block."))?;
    let payload_start = start + "<!-- ".len() + marker.len() + 1;
    let end = content[payload_start..]
        .find("-->")
        .map(|offset| payload_start + offset)
        .ok_or_else(|| format!("The `{marker}` block is not closed."))?;
    Ok(content[payload_start..end].trim())
}

fn extract_json_block(content: &str, marker: &str) -> Result<Value, String> {
    let payload = extract_payload(content, marker)?;
    serde_json::from_str(payload)
        .map_err(|error| format!("The `{marker}` block is invalid JSON: {error}"))
}

pub fn parse_backup_markdown(content: &str) -> Result<BackupDocument, String> {
    if content.len() > MAX_BACKUP_BYTES {
        return Err("This backup is larger than the 16 MB import limit.".into());
    }
    let metadata_value = extract_json_block(content, METADATA_MARKER)?;
    let metadata: BackupMetadata = serde_json::from_value(metadata_value)
        .map_err(|error| format!("The backup metadata is invalid: {error}"))?;
    if !matches!(metadata.schema_version, 1 | 2) {
        return Err(format!(
            "This backup uses unsupported schema version {}. This app supports versions 1 and 2.",
            metadata.schema_version
        ));
    }
    if metadata.application != "DistroMigrator" {
        return Err("This is not a DistroMigrator backup.".into());
    }
    if metadata.schema_version == 2 {
        let expected: String =
            serde_json::from_value(extract_json_block(content, INTEGRITY_MARKER)?)
                .map_err(|_| "The backup integrity block is invalid.".to_string())?;
        let payloads = [
            METADATA_MARKER,
            PACKAGES_MARKER,
            TOOLS_MARKER,
            DOTFILES_MARKER,
        ]
        .map(|marker| extract_payload(content, marker))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
        if digest_payloads(&payloads) != expected {
            return Err(
                "Backup integrity check failed. The Markdown inventory was changed or damaged."
                    .into(),
            );
        }
    }

    let package_groups: Vec<BackupPackageGroup> =
        serde_json::from_value(extract_json_block(content, PACKAGES_MARKER)?)
            .map_err(|error| format!("The package block is invalid: {error}"))?;
    let tools: Vec<ToolInfo> =
        serde_json::from_value(extract_json_block(content, TOOLS_MARKER)?)
            .map_err(|error| format!("The toolchain block is invalid: {error}"))?;
    let dotfiles: Vec<DotfileBackup> =
        serde_json::from_value(extract_json_block(content, DOTFILES_MARKER)?)
            .map_err(|error| format!("The configuration block is invalid: {error}"))?;

    let mut seen = HashSet::new();
    for group in &package_groups {
        if group.manager.is_empty() {
            return Err("A package group has no manager.".into());
        }
        for package in &group.packages {
            if package.manager != group.manager
                || !seen.insert((group.manager.as_str(), package.name.as_str()))
            {
                return Err("The backup contains a mismatched or duplicate package entry.".into());
            }
        }
    }
    let mut seen_paths = HashSet::new();
    for backup in &dotfiles {
        for entry in &backup.entries {
            let normalized = entry.path.replace('\\', "/");
            let path = std::path::Path::new(&normalized);
            if normalized.is_empty()
                || normalized.contains(':')
                || normalized.starts_with('/')
                || normalized
                    .split('/')
                    .any(|part| part.is_empty() || matches!(part, "." | ".."))
                || path
                    .components()
                    .any(|part| !matches!(part, std::path::Component::Normal(_)))
                || !seen_paths.insert(normalized)
            {
                return Err("The backup contains an unsafe configuration path.".into());
            }
            let bytes = match entry.encoding.as_str() {
                "utf-8" => entry.content.len(),
                "base64" => BASE64
                    .decode(&entry.content)
                    .map_err(|_| "Invalid base64 configuration content.".to_string())?
                    .len(),
                _ => return Err("Unknown configuration content encoding.".into()),
            };
            if bytes > 2 * 1024 * 1024 || bytes as u64 != entry.size {
                return Err("The backup contains an invalid configuration file size.".into());
            }
        }
    }
    for path in &seen_paths {
        if seen_paths
            .iter()
            .any(|other| other != path && other.starts_with(&format!("{path}/")))
        {
            return Err("The backup contains a file and a nested path with the same name.".into());
        }
    }

    Ok(BackupDocument {
        metadata,
        package_groups,
        tools,
        dotfiles,
    })
}

pub fn write_backup_file(path: &str, markdown: &str) -> Result<String, String> {
    parse_backup_markdown(markdown)?;
    let target = std::path::Path::new(path);
    if target.extension().and_then(|extension| extension.to_str()) != Some("md") {
        return Err("DistroMigrator backups must use the `.md` extension.".into());
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| format!("Could not prepare backup filename: {error}"))?
        .as_nanos();
    let temporary = target.with_extension(format!("md.tmp-{}-{nonce}", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|error| format!("Could not create temporary backup: {error}"))?;
    let result = (|| -> std::io::Result<()> {
        file.write_all(markdown.as_bytes())?;
        file.sync_all()?;
        drop(file);
        replace_file(&temporary, target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result.map_err(|error| format!("Could not save {}: {error}", target.display()))?;
    Ok(target.to_string_lossy().to_string())
}

pub(crate) fn replace_file(
    source: &std::path::Path,
    target: &std::path::Path,
) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let source: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
        let target: Vec<u16> = target.as_os_str().encode_wide().chain(Some(0)).collect();
        let flags = windows_sys::Win32::Storage::FileSystem::MOVEFILE_REPLACE_EXISTING
            | windows_sys::Win32::Storage::FileSystem::MOVEFILE_WRITE_THROUGH;
        let moved = unsafe {
            windows_sys::Win32::Storage::FileSystem::MoveFileExW(
                source.as_ptr(),
                target.as_ptr(),
                flags,
            )
        };
        if moved == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        fs::rename(source, target)
    }
}

pub fn read_backup_file(path: &str) -> Result<String, String> {
    let target = std::path::Path::new(path);
    if target.extension().and_then(|extension| extension.to_str()) != Some("md") {
        return Err("DistroMigrator can only import Markdown backup files.".into());
    }
    let metadata = fs::metadata(target)
        .map_err(|error| format!("Could not read {}: {error}", target.display()))?;
    if metadata.len() > 16 * 1024 * 1024 {
        return Err("This backup is larger than the 16 MB import limit.".into());
    }
    let file = fs::File::open(target)
        .map_err(|error| format!("Could not read {}: {error}", target.display()))?;
    let mut limited = file.take((MAX_BACKUP_BYTES + 1) as u64);
    let mut content = String::new();
    use std::io::Read;
    limited
        .read_to_string(&mut content)
        .map_err(|error| format!("Could not read {} as UTF-8 text: {error}", target.display()))?;
    if content.len() > MAX_BACKUP_BYTES {
        return Err("This backup is larger than the 16 MB import limit.".into());
    }
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DotfileEntry, PackageRecord, ScanResult, SystemInfo};

    fn sample_scan() -> ScanResult {
        ScanResult {
            system: SystemInfo {
                os: "Linux".into(),
                os_name: "Linux".into(),
                architecture: "x86_64".into(),
                distro: None,
                package_managers: vec![],
                tools: vec![],
                detected_at: "2026-01-01".into(),
            },
            packages: vec![PackageRecord {
                name: "git".into(),
                version: "".into(),
                manager: "pacman".into(),
                explicitly_installed: true,
            }],
            dotfiles: vec![DotfileBackup {
                source_path: "/home/test/.gitconfig".into(),
                entries: vec![DotfileEntry {
                    path: ".gitconfig".into(),
                    content: "[user]\nname = Test\n".into(),
                    encoding: "utf-8".into(),
                    size: 19,
                }],
            }],
            warnings: vec![],
        }
    }

    #[test]
    fn backup_round_trip_keeps_packages_and_config() {
        let parsed = parse_backup_markdown(&build_backup_markdown(&sample_scan())).unwrap();
        assert_eq!(parsed.package_groups[0].packages[0].name, "git");
        assert_eq!(
            parsed.dotfiles[0].entries[0].content,
            "[user]\nname = Test\n"
        );
    }

    #[test]
    fn incomplete_or_unsupported_backup_is_rejected() {
        let backup = build_backup_markdown(&sample_scan());
        let missing = backup.replace("<!-- distro-migrator:packages", "<!-- removed:packages");
        assert!(
            parse_backup_markdown(&missing)
                .unwrap_err()
                .contains("missing")
        );
        let unsupported = backup.replace("\"schemaVersion\": 2", "\"schemaVersion\": 3");
        assert!(
            parse_backup_markdown(&unsupported)
                .unwrap_err()
                .contains("unsupported schema")
        );
    }

    #[test]
    fn changed_inventory_fails_integrity_check() {
        let backup = build_backup_markdown(&sample_scan());
        let changed = backup.replace("\"name\": \"git\"", "\"name\": \"curl\"");
        assert!(
            parse_backup_markdown(&changed)
                .unwrap_err()
                .contains("integrity")
        );
    }

    #[test]
    fn unsafe_paths_and_duplicate_packages_are_rejected() {
        let mut scan = sample_scan();
        scan.dotfiles[0].entries[0].path = "../outside".into();
        assert!(
            parse_backup_markdown(&build_backup_markdown(&scan))
                .unwrap_err()
                .contains("unsafe")
        );
        let mut scan = sample_scan();
        scan.packages.push(scan.packages[0].clone());
        assert!(
            parse_backup_markdown(&build_backup_markdown(&scan))
                .unwrap_err()
                .contains("duplicate")
        );
    }

    #[test]
    fn backup_file_write_and_read_round_trip_in_a_temp_directory() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "distromigrator-backup-{}-{nonce}.md",
            std::process::id()
        ));
        let markdown = build_backup_markdown(&sample_scan());

        write_backup_file(path.to_str().unwrap(), &markdown).unwrap();
        let restored = read_backup_file(path.to_str().unwrap()).unwrap();
        let parsed = parse_backup_markdown(&restored).unwrap();

        assert_eq!(restored, markdown);
        assert_eq!(parsed.package_groups[0].packages[0].name, "git");
        std::fs::remove_file(path).unwrap();
    }
}
