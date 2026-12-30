use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    process::Stdio,
    time::{SystemTime, UNIX_EPOCH},
};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use tokio::time::{Duration, timeout};

use crate::models::{DotfileBackup, DotfileEntry, PackageRecord, SystemInfo};

const MAX_DOTFILE_FILE_SIZE: u64 = 2 * 1024 * 1024;
const MAX_DOTFILE_ENTRIES: usize = 500;

async fn read_command(executable: &str, args: &[&str]) -> Result<String, String> {
    read_command_with_timeout(executable, args, Duration::from_secs(60)).await
}

async fn read_command_with_timeout(
    executable: &str,
    args: &[&str],
    limit: Duration,
) -> Result<String, String> {
    let path = crate::system::resolve_executable(executable).unwrap_or_else(|| executable.into());
    let mut command = crate::process::command(path);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    match timeout(limit, command.output()).await {
        Ok(Ok(output)) if output.status.success() => {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        }
        Ok(Ok(output)) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let detail = if stderr.is_empty() {
                String::from_utf8_lossy(&output.stdout).trim().to_string()
            } else {
                stderr
            };
            Err(format!(
                "{executable} exited with {}: {detail}",
                output.status
            ))
        }
        Ok(Err(error)) => Err(error.to_string()),
        Err(_) => Err(format!("{executable} timed out while scanning packages")),
    }
}

fn records(manager: &str, names: Vec<String>) -> Vec<PackageRecord> {
    records_with_versions(
        manager,
        names
            .into_iter()
            .map(|name| (name, String::new()))
            .collect(),
    )
}

fn records_with_versions(manager: &str, entries: Vec<(String, String)>) -> Vec<PackageRecord> {
    let mut seen = HashSet::new();
    entries
        .into_iter()
        .map(|(name, version)| (name.trim().to_string(), version.trim().to_string()))
        .filter(|(name, _)| !name.is_empty())
        .filter(|(name, _)| seen.insert(name.clone()))
        .map(|(name, version)| PackageRecord {
            name,
            version,
            manager: manager.to_string(),
            explicitly_installed: true,
        })
        .collect()
}

fn parse_winget_export_with_versions(output: &str) -> Result<Vec<(String, String)>, String> {
    let manifest: serde_json::Value =
        serde_json::from_str(output.trim_start_matches('\u{feff}'))
            .map_err(|error| format!("WinGet exported invalid JSON: {error}"))?;
    let sources = manifest["Sources"]
        .as_array()
        .ok_or("WinGet export is missing its Sources array.")?;
    Ok(sources
        .iter()
        .filter(|source| source["SourceDetails"]["Name"].as_str() == Some("winget"))
        .filter_map(|source| source["Packages"].as_array())
        .flat_map(|packages| packages.iter())
        .filter_map(|package| {
            let id = package["PackageIdentifier"].as_str()?;
            if id.is_empty()
                || !id.chars().all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_' | '+')
                })
            {
                return None;
            }
            let version = package["Version"]
                .as_str()
                .or_else(|| package["PackageVersion"].as_str())
                .unwrap_or_default()
                .trim()
                .to_string();
            Some((id.to_owned(), version))
        })
        .collect())
}

#[cfg(test)]
fn parse_winget_export(output: &str) -> Result<Vec<String>, String> {
    Ok(parse_winget_export_with_versions(output)?
        .into_iter()
        .map(|(name, _)| name)
        .collect())
}

pub(crate) async fn scan_winget_packages_with_versions() -> Result<Vec<(String, String)>, String> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "distromigrator-winget-{}-{nonce}.json",
        std::process::id()
    ));
    let file = path.to_string_lossy().to_string();
    let result = read_command_with_timeout(
        "winget",
        &[
            "export",
            "--output",
            &file,
            "--source",
            "winget",
            "--include-versions",
            "--accept-source-agreements",
            "--disable-interactivity",
        ],
        Duration::from_secs(180),
    )
    .await;
    let contents = match result {
        Ok(_) => fs::read_to_string(&path).map_err(|error| error.to_string()),
        Err(error) => Err(error),
    };
    let _ = fs::remove_file(&path);
    parse_winget_export_with_versions(&contents?)
}

pub(crate) async fn scan_winget_packages() -> Result<Vec<String>, String> {
    Ok(scan_winget_packages_with_versions()
        .await?
        .into_iter()
        .map(|(name, _)| name)
        .collect())
}

/// Offline inventory when WinGet cannot reach or initialize its source.
/// Display names are inventory only: they are never treated as install IDs.
async fn scan_windows_inventory() -> Result<Vec<PackageRecord>, String> {
    let script = r#"$ErrorActionPreference='Stop'; [Console]::OutputEncoding = [System.Text.UTF8Encoding]::new(); $paths = @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'); $apps = @(Get-ItemProperty -Path $paths -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -and $_.SystemComponent -ne 1 } | Select-Object @{n='name';e={$_.DisplayName}},@{n='version';e={[string]$_.DisplayVersion}} | Sort-Object name -Unique); ConvertTo-Json -InputObject $apps -Compress"#;
    let output = read_command(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    )
    .await?;
    parse_windows_inventory(&output)
}

fn parse_windows_inventory(output: &str) -> Result<Vec<PackageRecord>, String> {
    let apps: Vec<serde_json::Value> = serde_json::from_str(output.trim_start_matches('\u{feff}'))
        .map_err(|error| format!("Windows inventory returned invalid JSON: {error}"))?;
    Ok(apps
        .iter()
        .filter_map(|app| {
            let name = app["name"].as_str()?.trim();
            if name.is_empty() {
                return None;
            }
            Some(PackageRecord {
                name: name.into(),
                version: app["version"].as_str().unwrap_or_default().into(),
                manager: "windows-inventory".into(),
                explicitly_installed: true,
            })
        })
        .collect())
}

fn parse_choco_list_with_versions(output: &str) -> Vec<(String, String)> {
    output
        .lines()
        .filter_map(|line| line.split_once('|'))
        .map(|(name, version)| (name.trim().to_string(), version.trim().to_string()))
        .filter(|(name, _)| !name.is_empty())
        .collect()
}

fn parse_apk_world(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            line.trim_start_matches('@')
                .split(['<', '>', '=', '~', '@'])
                .next()
                .unwrap_or_default()
        })
        .filter(|name| !name.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn parse_zypper_explicit(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| {
            let mut columns = line.split('|').map(str::trim);
            if columns.next()? != "i+" {
                return None;
            }
            let name = columns.next()?;
            (!name.is_empty()).then(|| name.to_string())
        })
        .collect()
}

fn parse_xbps_manual(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|pkgver| {
            let (name, version) = pkgver.rsplit_once('-')?;
            (version.starts_with(|character: char| character.is_ascii_digit())
                && version.contains('_')
                && !name.is_empty())
            .then(|| name.to_string())
        })
        .collect()
}

fn parse_gentoo_world(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with('@'))
        .filter_map(|atom| {
            let atom = atom.trim_start_matches(['<', '>', '=', '~']);
            let atom = atom.split("::").next()?.split(':').next()?;
            let atom = match atom.rsplit_once('-') {
                Some((name, version)) if version.starts_with(|c: char| c.is_ascii_digit()) => name,
                _ => atom,
            };
            let (category, package) = atom.split_once('/')?;
            (!category.is_empty()
                && !package.is_empty()
                && atom.chars().all(|character| {
                    character.is_ascii_alphanumeric()
                        || matches!(character, '.' | '_' | '-' | '+' | '/')
                }))
            .then(|| atom.to_string())
        })
        .collect()
}

pub(crate) fn parse_nix_profile(output: &str) -> Result<Vec<String>, String> {
    let value: serde_json::Value = serde_json::from_str(output)
        .map_err(|error| format!("Nix profile returned invalid JSON: {error}"))?;
    let entries = value
        .get("elements")
        .and_then(serde_json::Value::as_object)
        .or_else(|| value.as_object())
        .ok_or("Nix profile did not return a JSON object with profile elements.")?;
    Ok(entries
        .values()
        .filter_map(|entry| {
            let source = entry.get("originalUrl")?.as_str()?;
            if source != "nixpkgs"
                && source != "flake:nixpkgs"
                && !source.starts_with("github:NixOS/nixpkgs/")
            {
                return None;
            }
            let attr = entry.get("attrPath")?.as_str()?;
            let name = attr.rsplit('.').next()?;
            (name.len() <= 128
                && !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '+')))
            .then(|| name.to_string())
        })
        .collect())
}

fn slackware_archive_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("/var/cache/packages"),
        PathBuf::from("/var/cache/slackpkg/packages"),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(PathBuf::from(home).join(".cache/distromigrator/slackware-packages"));
    }
    dirs
}

pub(crate) fn slackware_archive_for(name: &str) -> Option<PathBuf> {
    if name.is_empty()
        || name.starts_with('-')
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+'))
    {
        return None;
    }
    find_slackware_archive(name, &slackware_archive_dirs())
}

fn find_slackware_archive(name: &str, directories: &[PathBuf]) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    for directory in directories {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let valid_archive = matches!(
                path.extension().and_then(|ext| ext.to_str()),
                Some("tgz" | "txz" | "tbz" | "tlz")
            );
            let exact_package = path
                .file_stem()
                .and_then(|file| file.to_str())
                .and_then(|file| file.strip_prefix(&format!("{name}-")))
                .and_then(|rest| rest.split('-').next())
                .is_some_and(|version| version.starts_with(|c: char| c.is_ascii_digit()));
            if entry.file_type().is_ok_and(|kind| kind.is_file())
                && valid_archive
                && exact_package
                && let Ok(path) = fs::canonicalize(path)
            {
                candidates.push(path);
            }
        }
    }
    candidates.sort();
    (candidates.len() == 1).then(|| candidates.remove(0))
}

pub(crate) fn has_slackware_archives() -> bool {
    slackware_archive_dirs().iter().any(|directory| {
        fs::read_dir(directory).ok().is_some_and(|entries| {
            entries.flatten().any(|entry| {
                entry.file_type().is_ok_and(|kind| kind.is_file())
                    && matches!(
                        entry.path().extension().and_then(|ext| ext.to_str()),
                        Some("tgz" | "txz" | "tbz" | "tlz")
                    )
            })
        })
    })
}

pub(crate) fn scan_slackware_database(path: &Path) -> Result<Vec<PackageRecord>, String> {
    let entries =
        fs::read_dir(path).map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let mut packages = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        if !entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_file()
        {
            continue;
        }
        let filename = entry.file_name().to_string_lossy().to_string();
        // Slackware records name-version-arch-build. The archive itself is not retained here.
        let parts = filename.rsplitn(4, '-').collect::<Vec<_>>();
        if parts.len() != 4 || parts[3].is_empty() {
            continue;
        }
        packages.push(PackageRecord {
            name: parts[3].into(),
            version: parts[2].into(),
            manager: "pkgtools-inventory".into(),
            explicitly_installed: true,
        });
    }
    packages.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(packages)
}

pub async fn scan_installed_packages(system: &SystemInfo) -> (Vec<PackageRecord>, Vec<String>) {
    let (mut packages, mut warnings) = scan_packages(system).await;
    let family = system
        .distro
        .as_ref()
        .map(|distro| distro.family.as_str())
        .unwrap_or("");
    // Backups keep explicit packages; restore must also recognise dependencies
    // that are already installed on the destination.
    let command: Option<(&str, &[&str], &str)> = match family {
        "debian" => Some((
            "dpkg-query",
            &[
                "-W",
                "-f=${binary:Package}\\t${Version}\\t${db:Status-Status}\\n",
            ],
            "apt",
        )),
        "arch" => Some(("pacman", &["-Q"], "pacman")),
        "fedora" => Some((
            "rpm",
            &["-qa", "--qf", "%{NAME}\\t%{VERSION}-%{RELEASE}\\n"],
            "dnf",
        )),
        "suse" => Some((
            "rpm",
            &["-qa", "--qf", "%{NAME}\\t%{VERSION}-%{RELEASE}\\n"],
            "zypper",
        )),
        "alpine" => Some(("apk", &["info", "-v"], "apk")),
        _ => None,
    };
    if let Some((executable, args, manager)) = command {
        match read_command(executable, args).await {
            Ok(output) => {
                let entries = if manager == "apt" {
                    installed_dpkg_versions(&output)
                } else if manager == "pacman" {
                    parse_space_version_lines(&output)
                } else if matches!(manager, "dnf" | "zypper") {
                    parse_tab_version_lines(&output)
                } else {
                    output
                        .lines()
                        .map(|line| (line.trim().to_string(), String::new()))
                        .collect()
                };
                packages.extend(records_with_versions(manager, entries));
            }
            Err(error) => warnings.push(format!("Installed package inventory failed: {error}")),
        }
    }
    (packages, warnings)
}

fn installed_dpkg_versions(output: &str) -> Vec<(String, String)> {
    output
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let name = parts.next()?;
            let second = parts.next()?;
            let (version, status) = match parts.next() {
                Some(status) => (second.trim(), status.trim()),
                None => ("", second.trim()),
            };
            (status == "installed").then(|| {
                (
                    name.split(':').next().unwrap_or(name).to_string(),
                    version.to_string(),
                )
            })
        })
        .collect()
}

#[cfg(test)]
fn installed_dpkg_names(output: &str) -> Vec<String> {
    installed_dpkg_versions(output)
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

fn parse_space_version_lines(output: &str) -> Vec<(String, String)> {
    output
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let name = parts.next()?.trim();
            if name.is_empty() {
                return None;
            }
            let version = parts.next().unwrap_or_default().trim();
            Some((name.to_string(), version.to_string()))
        })
        .collect()
}

fn parse_tab_version_lines(output: &str) -> Vec<(String, String)> {
    output
        .lines()
        .filter_map(|line| {
            let (name, version) = match line.split_once('\t') {
                Some((n, v)) => (n.trim(), v.trim()),
                None => (line.trim(), ""),
            };
            (!name.is_empty()).then(|| (name.to_string(), version.to_string()))
        })
        .collect()
}

pub async fn scan_packages(system: &SystemInfo) -> (Vec<PackageRecord>, Vec<String>) {
    let mut result = Vec::new();
    let mut warnings = Vec::new();

    if system.os == "Windows" {
        if system
            .package_managers
            .iter()
            .any(|manager| manager.id == "winget" && manager.available)
        {
            match scan_winget_packages_with_versions().await {
                Ok(entries) => result.extend(records_with_versions("winget", entries)),
                Err(error) => warnings.push(format!("WinGet scan failed: {error}")),
            }
        }
        if system
            .package_managers
            .iter()
            .any(|manager| manager.id == "choco" && manager.available)
        {
            match read_command("choco", &["list", "--limit-output"]).await {
                Ok(output) => result.extend(records_with_versions(
                    "choco",
                    parse_choco_list_with_versions(&output),
                )),
                Err(error) => warnings.push(format!("Chocolatey scan failed: {error}")),
            }
        }
        match scan_windows_inventory().await {
            Ok(apps) => {
                if !apps.is_empty() {
                    warnings.push("Windows registry display names are included as inventory only. They are never treated as verified installation IDs.".into());
                }
                result.extend(apps);
            }
            Err(error) => warnings.push(format!("Windows registry inventory failed: {error}")),
        }
        return (result, warnings);
    }

    let family = system
        .distro
        .as_ref()
        .map(|distro| distro.family.as_str())
        .unwrap_or("linux");

    let native_manager = match family {
        "arch" => Some("pacman"),
        "debian" => Some("apt"),
        "fedora" => Some("dnf"),
        "suse" => Some("zypper"),
        "alpine" => Some("apk"),
        "void" => Some("xbps"),
        "gentoo" => Some("emerge"),
        "nixos" => Some("nix"),
        "slackware" => None,
        _ => None,
    };
    let native_available = native_manager.is_none_or(|manager| {
        system
            .package_managers
            .iter()
            .any(|candidate| candidate.id == manager && candidate.available)
    });
    if !native_available {
        warnings.push(format!(
            "Native manager `{}` was not detected; system packages were not scanned.",
            native_manager.unwrap_or_default()
        ));
    }

    if native_available {
        match family {
        "arch" => {
            match read_command("pacman", &["-Qe"]).await {
                Ok(output) => result.extend(records_with_versions(
                    "pacman",
                    parse_space_version_lines(&output),
                )),
                Err(error) => warnings.push(format!("Pacman scan failed: {error}")),
            }
        }
        "debian" => {
            match read_command("apt-mark", &["showmanual"]).await {
                Ok(output) => {
                    let version_map: std::collections::HashMap<String, String> = read_command(
                        "dpkg-query",
                        &["-W", "-f=${binary:Package}\\t${Version}\\t${db:Status-Status}\\n"],
                    )
                    .await
                    .map(|raw| installed_dpkg_versions(&raw).into_iter().collect())
                    .unwrap_or_default();
                    let entries = output
                        .lines()
                        .map(str::trim)
                        .filter(|line| !line.is_empty())
                        .map(|name| {
                            let base = name.split(':').next().unwrap_or(name);
                            let ver = version_map.get(base).cloned().unwrap_or_default();
                            (name.to_string(), ver)
                        })
                        .collect();
                    result.extend(records_with_versions("apt", entries));
                }
                Err(error) => warnings.push(format!("APT scan failed: {error}")),
            }
        }
        "fedora" => {
            let query = ["repoquery", "--userinstalled", "-q", "--qf", "%{name}\\t%{version}-%{release}"];
            if let Ok(output) = read_command("dnf", &query).await {
                result.extend(records_with_versions(
                    "dnf",
                    parse_tab_version_lines(&output),
                ));
            } else if let Ok(output) =
                read_command("rpm", &["-qa", "--userinstalled", "--qf", "%{name}\\t%{version}-%{release}\\n"]).await
            {
                result.extend(records_with_versions(
                    "dnf",
                    parse_tab_version_lines(&output),
                ));
            } else {
                warnings.push("DNF scan failed: neither DNF nor RPM returned the user-installed package list.".into());
            }
        }
        "suse" => {
            match read_command("zypper", &["--non-interactive", "search", "--installed-only", "--type", "package"]).await {
                Ok(output) => result.extend(records("zypper", parse_zypper_explicit(&output))),
                Err(error) => warnings.push(format!("Zypper scan failed: {error}")),
            }
        }
        "alpine" => {
            match fs::read_to_string("/etc/apk/world") {
                Ok(output) => result.extend(records("apk", parse_apk_world(&output))),
                Err(error) => warnings.push(format!("Alpine world file could not be read: {error}")),
            }
        }
        "void" => {
            match read_command("xbps-query", &["-m"]).await {
                Ok(output) => result.extend(records("xbps", parse_xbps_manual(&output))),
                Err(error) => warnings.push(format!("XBPS scan failed: {error}")),
            }
        }
        "gentoo" => {
            match fs::read_to_string("/var/lib/portage/world") {
                Ok(output) => {
                    let names = parse_gentoo_world(&output);
                    let entries = output.lines().filter(|line| {
                        let line = line.trim();
                        !line.is_empty() && !line.starts_with('#')
                    }).count();
                    if names.len() < entries {
                        warnings.push("Portage custom sets and unsupported world atoms were skipped; review the exported list.".into());
                    }
                    result.extend(records("emerge", names));
                }
                Err(error) => warnings.push(format!("Portage world file could not be read: {error}")),
            }
        }
        "nixos" => {
            match read_command("nix", &["profile", "list", "--json"]).await {
                Ok(output) => match parse_nix_profile(&output) {
                    Ok(names) => result.extend(records("nix", names)),
                    Err(error) => warnings.push(error),
                },
                Err(error) => warnings.push(format!("Nix user profile scan failed: {error}")),
            }
            warnings.push("NixOS system packages and non-nixpkgs or flake profile entries require declarative/manual restoration; system configuration was not changed.".into());
        }
        "slackware" => {
            let database = if Path::new("/var/lib/pkgtools/packages").is_dir() { Path::new("/var/lib/pkgtools/packages") } else { Path::new("/var/log/packages") };
            match scan_slackware_database(database) {
                Ok(packages) => result.extend(packages),
                Err(error) => warnings.push(error),
            }
            warnings.push("Slackware pkgtools stores installed package records, not installable archives. Restore needs a separately verified local archive and is disabled for inventory entries.".into());
        }
        other => warnings.push(format!("No explicit-package scanner is available for the {other} distro family. Cross-distro stores will still be scanned.")),
    }
    }

    if system
        .package_managers
        .iter()
        .any(|manager| manager.id == "flatpak" && manager.available)
    {
        match read_command(
            "flatpak",
            &["list", "--app", "--columns=application,version"],
        )
        .await
        {
            Ok(output) => result.extend(records_with_versions(
                "flatpak",
                parse_tab_version_lines(&output),
            )),
            Err(error) => warnings.push(format!("Flatpak scan failed: {error}")),
        }
    }

    if system
        .package_managers
        .iter()
        .any(|manager| manager.id == "snap" && manager.available)
    {
        match read_command("snap", &["list", "--color=false"]).await {
            Ok(output) => {
                let entries = output
                    .lines()
                    .skip(1)
                    .filter_map(|line| {
                        let mut cols = line.split_whitespace();
                        let name = cols.next()?.to_string();
                        let version = cols.next().unwrap_or_default().to_string();
                        Some((name, version))
                    })
                    .collect();
                result.extend(records_with_versions("snap", entries));
            }
            Err(error) => warnings.push(format!("Snap scan failed: {error}")),
        }
    }

    if system
        .package_managers
        .iter()
        .any(|manager| manager.id == "brew" && manager.available)
    {
        match read_command("brew", &["leaves"]).await {
            Ok(output) => {
                let version_map: std::collections::HashMap<String, String> =
                    read_command("brew", &["list", "--versions"])
                        .await
                        .map(|raw| parse_space_version_lines(&raw).into_iter().collect())
                        .unwrap_or_default();
                let entries = output
                    .lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(|name| {
                        let ver = version_map.get(name).cloned().unwrap_or_default();
                        (name.to_string(), ver)
                    })
                    .collect();
                result.extend(records_with_versions("brew", entries));
            }
            Err(error) => warnings.push(format!("Homebrew scan failed: {error}")),
        }
    }

    (result, warnings)
}

fn should_skip_directory(name: &str) -> bool {
    matches!(
        name,
        ".git" | "node_modules" | "target" | ".cache" | "__pycache__"
    )
}

fn collect_files(path: &Path, entries: &mut Vec<PathBuf>, warnings: &mut Vec<String>) {
    let Ok(read_dir) = fs::read_dir(path) else {
        warnings.push(format!("Could not read {}", path.display()));
        return;
    };

    let mut children = read_dir.filter_map(Result::ok).collect::<Vec<_>>();
    children.sort_by_key(|entry| entry.file_name());

    for child in children {
        if entries.len() >= MAX_DOTFILE_ENTRIES {
            warnings.push(format!(
                "Stopped after {MAX_DOTFILE_ENTRIES} configuration files"
            ));
            return;
        }

        let child_path = child.path();
        let Ok(metadata) = fs::symlink_metadata(&child_path) else {
            continue;
        };

        if metadata.file_type().is_symlink() {
            warnings.push(format!("Skipped symbolic link {}", child_path.display()));
            continue;
        }

        if metadata.is_dir() {
            if should_skip_directory(&child.file_name().to_string_lossy()) {
                continue;
            }
            collect_files(&child_path, entries, warnings);
        } else if metadata.is_file() {
            entries.push(child_path);
        }
    }
}

fn relative_path(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn encode_file(path: &Path) -> Option<(String, String, u64)> {
    let metadata = fs::metadata(path).ok()?;
    if metadata.len() > MAX_DOTFILE_FILE_SIZE {
        return None;
    }

    let bytes = fs::read(path).ok()?;
    let size = bytes.len() as u64;
    match String::from_utf8(bytes.clone()) {
        Ok(content) => Some((content, "utf-8".into(), size)),
        Err(_) => Some((BASE64.encode(bytes), "base64".into(), size)),
    }
}

pub fn scan_dotfiles(paths: &[String]) -> (Vec<DotfileBackup>, Vec<String>) {
    let mut backups = Vec::new();
    let mut warnings = Vec::new();

    for selected in paths {
        let path = PathBuf::from(selected);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(_) => {
                warnings.push(format!("Selected path no longer exists: {selected}"));
                continue;
            }
        };
        if metadata.file_type().is_symlink() {
            warnings.push(format!("Skipped symbolic link {selected}"));
            continue;
        }

        let mut files = Vec::new();
        if metadata.is_dir() {
            collect_files(&path, &mut files, &mut warnings);
        } else if metadata.is_file() {
            files.push(path.clone());
        }

        let entries = files
            .into_iter()
            .filter_map(|file| {
                let root = if path.is_dir() {
                    path.as_path()
                } else {
                    file.parent().unwrap_or(Path::new("/"))
                };
                let relative = relative_path(&file, root);
                encode_file(&file).map(|(content, encoding, size)| DotfileEntry {
                    path: relative,
                    content,
                    encoding,
                    size,
                })
            })
            .collect::<Vec<_>>();

        backups.push(DotfileBackup {
            source_path: path.to_string_lossy().to_string(),
            entries,
        });
    }

    (backups, warnings)
}

/// A small allowlist of user configuration files associated with detected apps.
/// Avoid scanning entire config directories, which may contain credentials.
pub fn discover_config_paths(package_names: &[String], tool_ids: &[String]) -> Vec<String> {
    #[cfg(target_os = "windows")]
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    #[cfg(not(target_os = "windows"))]
    let home = std::env::var_os("HOME");
    let Some(home) = home else { return Vec::new() };
    let home = PathBuf::from(home);
    let present = |name: &str| {
        package_names
            .iter()
            .any(|package| package.to_ascii_lowercase().contains(name))
            || tool_ids.iter().any(|tool| tool == name)
    };
    let candidates: &[(&str, &[&str])] = &[
        ("git", &[".gitconfig", ".config/git/config"]),
        ("bash", &[".bashrc", ".bash_profile"]),
        ("zsh", &[".zshrc"]),
        ("fish", &[".config/fish/config.fish"]),
        ("starship", &[".config/starship.toml"]),
        ("nvim", &[".config/nvim/init.lua", ".config/nvim/init.vim"]),
        (
            "neovim",
            &[".config/nvim/init.lua", ".config/nvim/init.vim"],
        ),
        ("vim", &[".vimrc"]),
        ("tmux", &[".tmux.conf"]),
        (
            "alacritty",
            &[
                ".config/alacritty/alacritty.toml",
                ".config/alacritty/alacritty.yml",
            ],
        ),
        ("kitty", &[".config/kitty/kitty.conf"]),
        ("wezterm", &[".wezterm.lua"]),
        ("hyprland", &[".config/hypr/hyprland.conf"]),
        ("sway", &[".config/sway/config"]),
    ];
    #[cfg(target_os = "windows")]
    let windows_candidates: &[(&str, &[&str])] = &[
        ("git", &[".gitconfig"]),
        (
            "code",
            &[
                "AppData/Roaming/Code/User/settings.json",
                "AppData/Roaming/Code/User/keybindings.json",
            ],
        ),
    ];
    #[cfg(not(target_os = "windows"))]
    let windows_candidates: &[(&str, &[&str])] = &[];
    let mut found = Vec::new();
    for (app, files) in candidates.iter().chain(windows_candidates.iter()) {
        if present(app) {
            for file in *files {
                let path = home.join(file);
                if path.is_file() && !path.is_symlink() {
                    found.push(path.to_string_lossy().into_owned());
                }
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

#[cfg(test)]
mod tests {
    use super::{
        installed_dpkg_names, parse_apk_world, parse_gentoo_world, parse_nix_profile,
        parse_winget_export, parse_xbps_manual, parse_zypper_explicit,
    };

    #[test]
    fn dpkg_inventory_excludes_removed_or_incomplete_packages() {
        assert_eq!(
            installed_dpkg_names(
                "git\tinstalled\nlibssl3:amd64\tinstalled\nold-app\tconfig-files\nbroken\tunpacked\n"
            ),
            ["git", "libssl3"]
        );
    }

    #[test]
    fn winget_export_uses_package_identifiers_from_the_winget_source() {
        let json = r#"{"Sources":[{"SourceDetails":{"Name":"winget"},"Packages":[{"PackageIdentifier":"Microsoft.VisualStudioCode"},{"PackageIdentifier":"Git.Git"}]},{"SourceDetails":{"Name":"msstore"},"Packages":[{"PackageIdentifier":"9WZDNCRFJ3PZ"}]}]}"#;
        assert_eq!(
            parse_winget_export(json).unwrap(),
            ["Microsoft.VisualStudioCode", "Git.Git"]
        );
    }

    #[test]
    fn alpine_world_keeps_explicit_package_names() {
        assert_eq!(
            parse_apk_world("# comment\ngit\npython3~3.12\n"),
            ["git", "python3"]
        );
    }

    #[test]
    fn zypper_search_keeps_user_installed_packages() {
        let table = "S | Name | Summary\ni+ | git | Version control\ni | libcurl | Library\n";
        assert_eq!(parse_zypper_explicit(table), ["git"]);
    }
    #[test]
    fn void_manual_list_removes_versions_without_changing_names() {
        assert_eq!(
            parse_xbps_manual("git-2.51.0_1\npython3-3.13.1_2\ninvalid\n"),
            ["git", "python3"]
        );
    }

    #[test]
    fn gentoo_world_keeps_package_atoms_and_skips_sets() {
        assert_eq!(
            parse_gentoo_world("# comment\napp-vcs/git\n>=dev-lang/python-3.13:3.13\n@custom\n"),
            ["app-vcs/git", "dev-lang/python"]
        );
    }

    #[test]
    fn nix_profile_only_keeps_nixpkgs_entries() {
        let json = r#"{"version":2,"elements":{"git":{"originalUrl":"nixpkgs","attrPath":"legacyPackages.x86_64-linux.git"},"custom":{"originalUrl":"github:owner/repo","attrPath":"packages.x86_64-linux.custom"}}}"#;
        assert_eq!(parse_nix_profile(json).unwrap(), ["git"]);
    }

    #[test]
    fn slackware_database_does_not_invent_archives() {
        let path = std::env::temp_dir().join(format!(
            "distromigrator-pkgtools-test-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("git-2.50-x86_64-1"), "PACKAGE NAME: git").unwrap();
        let records = super::scan_slackware_database(&path).unwrap();
        assert_eq!(records[0].name, "git");
        assert_eq!(records[0].version, "2.50");
        assert_eq!(records[0].manager, "pkgtools-inventory");
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn slackware_plans_only_an_existing_exact_name_archive() {
        let directory = std::env::temp_dir().join(format!(
            "distromigrator-slackware-cache-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("git-2.50-x86_64-1.txz"), b"archive").unwrap();
        std::fs::write(directory.join("git-extra-1-x86_64-1.txz"), b"archive").unwrap();
        let found = super::find_slackware_archive("git", std::slice::from_ref(&directory));
        assert_eq!(found.unwrap().file_name().unwrap(), "git-2.50-x86_64-1.txz");
        assert!(super::find_slackware_archive("curl", std::slice::from_ref(&directory)).is_none());
        assert!(
            super::find_slackware_archive("../git", std::slice::from_ref(&directory)).is_none()
        );
        std::fs::write(directory.join("git-2.51-x86_64-1.txz"), b"archive").unwrap();
        assert!(super::find_slackware_archive("git", std::slice::from_ref(&directory)).is_none());
        std::fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn windows_offline_inventory_preserves_names_and_versions_without_install_ids() {
        let apps = super::parse_windows_inventory(
            "\u{feff}[{\"name\":\"Example App\",\"version\":\"2.0\"}]",
        )
        .unwrap();
        assert_eq!(apps[0].name, "Example App");
        assert_eq!(apps[0].version, "2.0");
        assert_eq!(apps[0].manager, "windows-inventory");
        assert!(super::parse_windows_inventory("[]").unwrap().is_empty());
        assert!(super::parse_windows_inventory("not JSON").is_err());
    }
}
