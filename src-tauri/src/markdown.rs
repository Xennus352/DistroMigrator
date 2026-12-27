use std::{collections::BTreeMap, fs};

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
            let names = group
                .packages
                .iter()
                .map(|package| package.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            format!("### {}\n\n{names}\n", group.manager)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn build_backup_markdown(scan: &ScanResult) -> String {
    let metadata = BackupMetadata {
        schema_version: 1,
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
    output.push_str("> The machine-readable blocks are the source of truth for restore. You may edit names inside the JSON blocks; keep the block markers intact.\n\n");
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
            output.push_str(&format!("### `{}`\n\n", backup.source_path));
            for entry in &backup.entries {
                output.push_str(&format!(
                    "- `{}` ({}, {} bytes)\n",
                    entry.path, entry.encoding, entry.size
                ));
            }
            output.push('\n');
        }
    }
    output.push_str(&json_block(DOTFILES_MARKER, &scan.dotfiles));
    output.push_str("\n\n---\n\nMade with DistroMigrator. Keep this file somewhere safe; it may contain sensitive configuration values.\n");
    output
}

fn extract_json_block(content: &str, marker: &str) -> Result<Value, String> {
    let start = content
        .find(&format!("<!-- {marker}\n"))
        .ok_or_else(|| format!("The backup is missing its `{marker}` block."))?;
    let payload_start = start + "<!-- ".len() + marker.len() + 1;
    let end = content[payload_start..]
        .find("-->")
        .map(|offset| payload_start + offset)
        .ok_or_else(|| format!("The `{marker}` block is not closed."))?;
    let payload = content[payload_start..end].trim();
    serde_json::from_str(payload)
        .map_err(|error| format!("The `{marker}` block is invalid JSON: {error}"))
}

pub fn parse_backup_markdown(content: &str) -> Result<BackupDocument, String> {
    let metadata_value = extract_json_block(content, METADATA_MARKER)?;
    let metadata: BackupMetadata = serde_json::from_value(metadata_value)
        .map_err(|error| format!("The backup metadata is invalid: {error}"))?;
    if metadata.schema_version != 1 {
        return Err(format!(
            "This backup uses unsupported schema version {}. This app supports version 1.",
            metadata.schema_version
        ));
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

    Ok(BackupDocument {
        metadata,
        package_groups,
        tools,
        dotfiles,
    })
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
        let unsupported = backup.replace("\"schemaVersion\": 1", "\"schemaVersion\": 2");
        assert!(
            parse_backup_markdown(&unsupported)
                .unwrap_err()
                .contains("unsupported schema")
        );
    }
}

pub fn write_backup_file(path: &str, markdown: &str) -> Result<String, String> {
    let target = std::path::Path::new(path);
    if target.extension().and_then(|extension| extension.to_str()) != Some("md") {
        return Err("DistroMigrator backups must use the `.md` extension.".into());
    }
    fs::write(target, markdown)
        .map_err(|error| format!("Could not write {}: {error}", target.display()))?;
    Ok(target.to_string_lossy().to_string())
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
    fs::read_to_string(target)
        .map_err(|error| format!("Could not read {} as UTF-8 text: {error}", target.display()))
}
