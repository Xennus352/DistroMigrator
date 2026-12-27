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
    let mut seen = HashSet::new();
    names
        .into_iter()
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .filter(|name| seen.insert(name.clone()))
        .map(|name| PackageRecord {
            name,
            version: String::new(),
            manager: manager.to_string(),
            explicitly_installed: true,
        })
        .collect()
}

fn parse_winget_export(output: &str) -> Result<Vec<String>, String> {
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
        .filter_map(|package| package["PackageIdentifier"].as_str())
        .filter(|id| {
            !id.is_empty()
                && id.chars().all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_' | '+')
                })
        })
        .map(ToOwned::to_owned)
        .collect())
}

async fn scan_winget_packages() -> Result<Vec<String>, String> {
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
            "--accept-source-agreements",
            "--disable-interactivity",
        ],
        Duration::from_secs(180),
    )
    .await;
    let contents = if result.is_ok() {
        fs::read_to_string(&path).map_err(|error| error.to_string())
    } else {
        Err(result.unwrap_err())
    };
    let _ = fs::remove_file(&path);
    parse_winget_export(&contents?)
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

fn parse_scoop_list(output: &str) -> Vec<String> {
    output
        .lines()
        .skip_while(|line| !line.trim_start().starts_with("----"))
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| line.split_whitespace().next().map(ToOwned::to_owned))
        .collect()
}

fn parse_choco_list(output: &str) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| line.split_once('|'))
        .map(|(name, _)| name.trim().to_string())
        .filter(|name| !name.is_empty())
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
            let atom =
                atom.trim_start_matches(|character| matches!(character, '<' | '>' | '=' | '~'));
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

pub async fn scan_packages(system: &SystemInfo) -> (Vec<PackageRecord>, Vec<String>) {
    let mut result = Vec::new();
    let mut warnings = Vec::new();

    if system.os == "Windows" {
        if system
            .package_managers
            .iter()
            .any(|manager| manager.id == "winget" && manager.available)
        {
            match scan_winget_packages().await {
                Ok(names) => result.extend(records("winget", names)),
                Err(error) => warnings.push(format!("WinGet scan failed: {error}")),
            }
        }
        if system
            .package_managers
            .iter()
            .any(|manager| manager.id == "scoop" && manager.available)
        {
            match read_command("scoop", &["list"]).await {
                Ok(output) => result.extend(records("scoop", parse_scoop_list(&output))),
                Err(error) => warnings.push(format!("Scoop scan failed: {error}")),
            }
        }
        if system
            .package_managers
            .iter()
            .any(|manager| manager.id == "choco" && manager.available)
        {
            match read_command("choco", &["list", "--limit-output"]).await {
                Ok(output) => result.extend(records("choco", parse_choco_list(&output))),
                Err(error) => warnings.push(format!("Chocolatey scan failed: {error}")),
            }
        }
        if result.is_empty() {
            match scan_windows_inventory().await {
                Ok(apps) => {
                    if !apps.is_empty() {
                        warnings.push("Using offline Windows app inventory. Display names are included in the Markdown, but need package IDs before automatic installation. Repair or update App Installer / WinGet, then rescan for installable IDs.".into());
                    }
                    result.extend(apps);
                }
                Err(error) => warnings.push(format!("Offline Windows inventory failed: {error}")),
            }
        }
        return (result, warnings);
    }

    let family = system
        .distro
        .as_ref()
        .map(|distro| distro.family.as_str())
        .unwrap_or("linux");

    match family {
        "arch" => {
            match read_command("pacman", &["-Qqe"]).await {
                Ok(output) => result.extend(records(
                    "pacman",
                    output.lines().map(ToOwned::to_owned).collect(),
                )),
                Err(error) => warnings.push(format!("Pacman scan failed: {error}")),
            }
        }
        "debian" => {
            match read_command("apt-mark", &["showmanual"]).await {
                Ok(output) => result.extend(records(
                    "apt",
                    output.lines().map(ToOwned::to_owned).collect(),
                )),
                Err(error) => warnings.push(format!("APT scan failed: {error}")),
            }
        }
        "fedora" => {
            let query = ["repoquery", "--userinstalled", "-q", "--qf", "%{name}"];
            if let Ok(output) = read_command("dnf", &query).await {
                result.extend(records(
                    "dnf",
                    output.lines().map(ToOwned::to_owned).collect(),
                ));
            } else if let Ok(output) =
                read_command("rpm", &["-qa", "--userinstalled", "--qf", "%{name}\\n"]).await
            {
                result.extend(records(
                    "dnf",
                    output.lines().map(ToOwned::to_owned).collect(),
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
        other => warnings.push(format!("No explicit-package scanner is available for the {other} distro family. Cross-distro stores will still be scanned.")),
    }

    if system
        .package_managers
        .iter()
        .any(|manager| manager.id == "flatpak" && manager.available)
    {
        match read_command("flatpak", &["list", "--app", "--columns=application"]).await {
            Ok(output) => result.extend(records(
                "flatpak",
                output.lines().map(ToOwned::to_owned).collect(),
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
                let names = output
                    .lines()
                    .skip(1)
                    .filter_map(|line| line.split_whitespace().next().map(ToOwned::to_owned))
                    .collect();
                result.extend(records("snap", names));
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
            Ok(output) => result.extend(records(
                "brew",
                output.lines().map(ToOwned::to_owned).collect(),
            )),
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

fn collect_files(path: &Path, root: &Path, entries: &mut Vec<PathBuf>, warnings: &mut Vec<String>) {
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
            collect_files(&child_path, root, entries, warnings);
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
            collect_files(&path, &path, &mut files, &mut warnings);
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
        parse_apk_world, parse_gentoo_world, parse_winget_export, parse_xbps_manual,
        parse_zypper_explicit,
    };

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
    #[test]
    fn scoop_inventory_ignores_preamble_headers_and_empty_lines() {
        let list = "Installed apps:\n\nName Version Source Updated Info\n---- ------- ------ ------- ----\ngit 2.50 main 2026-12-02\n7zip 24.0 main 2026-12-02\n";
        assert_eq!(super::parse_scoop_list(list), ["git", "7zip"]);
        assert!(super::parse_scoop_list("No apps installed.").is_empty());
    }
}
