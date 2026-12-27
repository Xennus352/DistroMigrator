use std::{
    collections::HashSet,
    env,
    path::{Path, PathBuf},
    process::Stdio,
};

use chrono::Utc;
use futures::future::join_all;
use tokio::time::{Duration, timeout};

use crate::models::{DistroInfo, PackageManagerInfo, SystemDetails, SystemInfo, ToolInfo};

const MANAGER_CANDIDATES: &[(&str, &str, &str)] = &[
    ("apt", "APT", "system"),
    ("dpkg", "dpkg", "system"),
    ("dnf", "DNF", "system"),
    ("zypper", "Zypper", "system"),
    ("apk", "apk", "system"),
    ("xbps", "XBPS", "system"),
    ("emerge", "Portage", "system"),
    ("nix", "Nix profiles", "user"),
    ("installpkg", "Slackware pkgtools", "system"),
    ("pacman", "Pacman", "system"),
    ("yay", "yay", "aur"),
    ("paru", "paru", "aur"),
    ("flatpak", "Flatpak", "cross-distro"),
    ("snap", "Snap", "cross-distro"),
    ("brew", "Homebrew", "cross-distro"),
    ("winget", "WinGet", "system"),
    ("choco", "Chocolatey", "system"),
];

const TOOL_CANDIDATES: &[(&str, &str, &[&str])] = &[
    ("git", "Git", &["--version"]),
    ("node", "Node.js", &["--version"]),
    ("npm", "npm", &["--version"]),
    ("pnpm", "pnpm", &["--version"]),
    ("bun", "Bun", &["--version"]),
    ("deno", "Deno", &["--version"]),
    ("python", "Python", &["--version"]),
    ("python3", "Python 3", &["--version"]),
    ("pipx", "pipx", &["--version"]),
    ("uv", "uv", &["--version"]),
    ("cargo", "Cargo", &["--version"]),
    ("rustc", "Rust compiler", &["--version"]),
    ("go", "Go", &["version"]),
    ("java", "Java", &["-version"]),
    ("dotnet", ".NET", &["--version"]),
    ("ruby", "Ruby", &["--version"]),
    ("php", "PHP", &["--version"]),
    ("docker", "Docker", &["--version"]),
    ("podman", "Podman", &["--version"]),
    ("kubectl", "kubectl", &["--version"]),
    ("terraform", "Terraform", &["--version"]),
    ("code", "Visual Studio Code", &["--version"]),
];

fn executable_path(name: &str) -> Option<PathBuf> {
    let executable = if name == "xbps" { "xbps-install" } else { name };
    let path = env::var_os("PATH")?;
    let mut candidates = Vec::new();

    for directory in env::split_paths(&path) {
        candidates.push(directory.join(executable));
        if cfg!(windows) {
            candidates.push(directory.join(format!("{executable}.exe")));
        }
    }

    #[cfg(windows)]
    {
        if let Some(root) = env::var_os("LOCALAPPDATA") {
            candidates.push(
                PathBuf::from(root)
                    .join("Microsoft/WindowsApps")
                    .join(format!("{name}.exe")),
            );
        }
        if name == "powershell" {
            if let Some(root) = env::var_os("SystemRoot") {
                candidates.push(
                    PathBuf::from(root).join("System32/WindowsPowerShell/v1.0/powershell.exe"),
                );
            }
        }
        if let Some(root) = env::var_os("ProgramData") {
            candidates.push(
                PathBuf::from(root)
                    .join("chocolatey/bin")
                    .join(format!("{name}.exe")),
            );
        }
    }
    candidates.into_iter().find(|candidate| candidate.is_file())
}

fn executable_exists(name: &str) -> bool {
    executable_path(name).is_some()
}

fn os_release_value(contents: &str, key: &str) -> String {
    contents
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, value)| {
            value
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_string()
        })
        .unwrap_or_default()
}

fn classify_distro(id: &str, name: &str, id_like: &[String]) -> (String, String) {
    let combined = format!("{} {}", id, name).to_lowercase();
    let likes = id_like.join(" ").to_lowercase();

    if id == "blackarch" || combined.contains("blackarch") {
        return ("arch".into(), "BlackArch".into());
    }
    if id == "arch" || combined.contains("arch linux") || likes.contains("arch") {
        return ("arch".into(), "Arch Linux".into());
    }
    if id == "ubuntu" {
        return ("debian".into(), "Ubuntu".into());
    }
    if id == "linuxmint" {
        return ("debian".into(), "Linux Mint".into());
    }
    if id == "pop" {
        return ("debian".into(), "Pop!_OS".into());
    }
    if id == "kali" {
        return ("debian".into(), "Kali Linux".into());
    }
    if id == "parrot" {
        return ("debian".into(), "Parrot OS".into());
    }
    if id == "debian" {
        return ("debian".into(), "Debian".into());
    }
    if matches!(id, "fedora" | "rhel" | "centos" | "rocky" | "almalinux")
        || likes.contains("fedora")
        || likes.contains("rhel")
        || likes.contains("centos")
    {
        return ("fedora".into(), "Fedora".into());
    }
    if id.starts_with("opensuse") || likes.contains("suse") {
        return ("suse".into(), "openSUSE".into());
    }
    if id == "gentoo" {
        return ("gentoo".into(), "Gentoo".into());
    }
    if id == "nixos" {
        return ("nixos".into(), "NixOS".into());
    }
    if id == "slackware" || likes.contains("slackware") {
        return ("slackware".into(), "Slackware".into());
    }
    if id == "void" || likes.contains("void") {
        return ("void".into(), "Void Linux".into());
    }
    if id == "alpine" || likes.contains("alpine") {
        return ("alpine".into(), "Alpine Linux".into());
    }
    if likes.contains("debian") {
        return ("debian".into(), "Debian family".into());
    }
    (
        "linux".into(),
        if name.is_empty() {
            "Linux".into()
        } else {
            name.into()
        },
    )
}

fn parse_os_release() -> Option<DistroInfo> {
    let contents = std::fs::read_to_string("/etc/os-release")
        .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
        .ok()?;
    let id = os_release_value(&contents, "ID");
    let name = os_release_value(&contents, "NAME");
    let version = os_release_value(&contents, "VERSION_ID");
    let codename = os_release_value(&contents, "VERSION_CODENAME");
    let pretty_name = os_release_value(&contents, "PRETTY_NAME");
    let id_like = os_release_value(&contents, "ID_LIKE")
        .split_whitespace()
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();

    let (family, variant) = classify_distro(&id, &name, &id_like);
    let blackarch_repo = Path::new("/etc/pacman.d/blackarch").exists()
        || std::fs::read_to_string("/etc/pacman.conf")
            .map(|contents| contents.to_lowercase().contains("blackarch"))
            .unwrap_or(false);
    let variant = if blackarch_repo && variant != "BlackArch" {
        "BlackArch".into()
    } else {
        variant
    };

    Some(DistroInfo {
        id: if id.is_empty() { "linux".into() } else { id },
        name: if pretty_name.is_empty() {
            name
        } else {
            pretty_name
        },
        version,
        codename,
        family,
        variant,
    })
}

#[cfg(any(windows, test))]
fn parse_windows_build(output: &str) -> Option<u32> {
    output
        .lines()
        .find(|line| line.contains("CurrentBuildNumber"))?
        .split_whitespace()
        .last()?
        .parse()
        .ok()
}

#[cfg(windows)]
async fn windows_build_number() -> Option<u32> {
    let mut command = crate::process::command("reg.exe");
    let output = tokio::time::timeout(
        Duration::from_secs(4),
        command
            .args([
                "query",
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
                "/v",
                "CurrentBuildNumber",
            ])
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    output
        .status
        .success()
        .then(|| parse_windows_build(&String::from_utf8_lossy(&output.stdout)))
        .flatten()
}

async fn command_version(executable: &str, args: &[&str]) -> (String, String) {
    let Some(path) = executable_path(executable) else {
        return (String::new(), String::new());
    };

    let mut command = crate::process::command(&path);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    match timeout(Duration::from_secs(3), command.output()).await {
        Ok(Ok(output)) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let raw = if stdout.trim().is_empty() {
                stderr
            } else {
                stdout
            };
            let first_line = raw.lines().next().unwrap_or_default().trim();
            (first_line.to_string(), path.to_string_lossy().to_string())
        }
        _ => (String::new(), path.to_string_lossy().to_string()),
    }
}

async fn detect_package_managers() -> Vec<PackageManagerInfo> {
    let futures = MANAGER_CANDIDATES
        .iter()
        .map(|(id, name, scope)| async move {
            let available = executable_exists(id);
            let version = if available {
                let (version, _) = command_version(id, &["--version"]).await;
                version
            } else {
                String::new()
            };

            PackageManagerInfo {
                id: (*id).to_string(),
                name: (*name).to_string(),
                available,
                version,
                scope: (*scope).to_string(),
            }
        });

    let mut detected = join_all(futures).await;
    if cfg!(target_os = "linux")
        && parse_os_release().is_some_and(|distro| distro.family == "slackware")
    {
        detected.push(PackageManagerInfo {
            id: "slackware-local".into(),
            name: "Slackware local archives".into(),
            available: executable_exists("installpkg") && crate::packages::has_slackware_archives(),
            version: String::new(),
            scope: "system".into(),
        });
    }
    detected
}

async fn detect_tools() -> Vec<ToolInfo> {
    let futures = TOOL_CANDIDATES.iter().map(|(id, name, args)| async move {
        let (version, path) = command_version(id, args).await;
        ToolInfo {
            id: (*id).to_string(),
            name: (*name).to_string(),
            version,
            path,
        }
    });

    join_all(futures)
        .await
        .into_iter()
        .filter(|tool| !tool.path.is_empty())
        .collect()
}

pub async fn detect_system() -> SystemInfo {
    let distro = if cfg!(target_os = "linux") {
        parse_os_release()
    } else {
        None
    };

    let (package_managers, tools) = tokio::join!(detect_package_managers(), detect_tools());
    let mut seen = HashSet::new();
    let tools = tools
        .into_iter()
        .filter(|tool| seen.insert(tool.id.clone()))
        .collect();

    #[cfg(windows)]
    let windows_build = windows_build_number().await;
    SystemInfo {
        os: if cfg!(target_os = "windows") {
            "Windows".into()
        } else if cfg!(target_os = "macos") {
            "macOS".into()
        } else {
            "Linux".into()
        },
        os_name: if cfg!(windows) {
            #[cfg(windows)]
            {
                match windows_build {
                    Some(build) if build >= 22000 => "Windows 11".into(),
                    Some(build) if build >= 10240 => "Windows 10".into(),
                    _ => "Windows (unsupported or undetermined)".into(),
                }
            }
            #[cfg(not(windows))]
            {
                String::new()
            }
        } else {
            env::consts::OS.into()
        },
        architecture: env::consts::ARCH.into(),
        distro,
        package_managers,
        tools,
        detected_at: Utc::now().to_rfc3339(),
    }
}

#[allow(dead_code)]
pub fn command_exists(name: &str) -> bool {
    executable_exists(name)
}

pub fn resolve_executable(name: &str) -> Option<PathBuf> {
    executable_path(name)
}

pub async fn get_system_details() -> SystemDetails {
    let hostname = hostname::get()
        .map(|h| h.to_string_lossy().to_string())
        .unwrap_or_else(|_| "unknown".into());

    let username = whoami::username();

    let os = if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else {
        "Linux"
    }
    .to_string();

    let os_version = if cfg!(target_os = "linux") {
        std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|contents| {
                contents
                    .lines()
                    .find(|l| l.starts_with("VERSION_ID="))
                    .map(|l| {
                        l.split('=')
                            .nth(1)
                            .unwrap_or("")
                            .trim_matches('"')
                            .to_string()
                    })
            })
            .unwrap_or_default()
    } else if cfg!(target_os = "windows") {
        #[cfg(windows)]
        {
            windows_build_number()
                .await
                .map(|build| format!("build {build}"))
                .unwrap_or_default()
        }
        #[cfg(not(windows))]
        {
            String::new()
        }
    } else {
        std::env::consts::OS.to_string()
    };

    let kernel = if cfg!(target_os = "linux") {
        std::fs::read_to_string("/proc/version")
            .ok()
            .and_then(|contents| contents.split_whitespace().nth(2).map(|s| s.to_string()))
            .unwrap_or_default()
    } else {
        "".to_string()
    };

    let arch = std::env::consts::ARCH.to_string();

    let cpu = sysinfo::System::new_all()
        .cpus()
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_else(|| "Unknown CPU".into());

    let cpu_cores = sysinfo::System::new_all()
        .physical_core_count()
        .unwrap_or(0);
    let cpu_threads = sysinfo::System::new_all().cpus().len();

    let cpu_freq = sysinfo::System::new_all()
        .cpus()
        .first()
        .map(|c| format!("{:.2} GHz", c.frequency() as f64 / 1000.0))
        .unwrap_or_default();

    let sys = sysinfo::System::new_all();
    let total_mem = sys.total_memory();
    let used_mem = sys.used_memory();
    let memory_total = format_bytes(total_mem);
    let memory_used = format_bytes(used_mem);
    let memory_percent = if total_mem > 0 {
        (used_mem as f32 / total_mem as f32) * 100.0
    } else {
        0.0
    };

    let shell = std::env::var("SHELL")
        .ok()
        .and_then(|p| {
            std::path::Path::new(&p)
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "bash".into());

    let shell_version = if cfg!(target_os = "linux") {
        crate::process::command(&shell)
            .arg("--version")
            .output()
            .await
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.lines().next().map(|l| l.to_string()))
            .map(|line| short_version(&line))
            .unwrap_or_default()
    } else {
        "".to_string()
    };

    let uptime = if cfg!(target_os = "linux") {
        std::fs::read_to_string("/proc/uptime")
            .ok()
            .and_then(|contents| contents.split_whitespace().next().map(|s| s.to_string()))
            .and_then(|s| s.parse::<f64>().ok())
            .map(format_uptime)
            .unwrap_or_default()
    } else {
        "".to_string()
    };

    SystemDetails {
        hostname,
        username,
        os,
        os_version,
        kernel,
        arch,
        cpu,
        cpu_cores,
        cpu_threads,
        cpu_freq,
        memory_total,
        memory_used,
        memory_percent,
        shell,
        shell_version,
        uptime,
    }
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    format!("{:.2} {}", size, UNITS[unit_idx])
}

/// Pull a bare version number out of a banner such as
/// "GNU bash, version 5.3.20(1)-release (x86_64-pc-linux-gnu)".
fn short_version(line: &str) -> String {
    let mut current = String::new();
    let mut best = String::new();
    for ch in line.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            current.push(ch);
        } else {
            if current.contains('.') && current.len() > best.len() {
                best = current.clone();
            }
            current.clear();
        }
    }
    if current.contains('.') && current.len() > best.len() {
        best = current;
    }
    if best.is_empty() {
        line.trim().to_string()
    } else {
        best.trim_end_matches('.').to_string()
    }
}

fn format_uptime(seconds: f64) -> String {
    let days = (seconds / 86400.0) as u64;
    let hours = ((seconds % 86400.0) / 3600.0) as u64;
    let minutes = ((seconds % 3600.0) / 60.0) as u64;
    if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn enterprise_linux_derivatives_use_the_rpm_family_scanner() {
        for (id, likes) in [
            ("rhel", vec![]),
            ("rocky", vec!["rhel".into()]),
            ("almalinux", vec!["centos".into()]),
        ] {
            assert_eq!(super::classify_distro(id, id, &likes).0, "fedora");
        }
    }

    #[test]
    fn void_and_gentoo_get_their_native_scanners() {
        assert_eq!(super::classify_distro("void", "Void Linux", &[]).0, "void");
        assert_eq!(
            super::classify_distro("gentoo", "Gentoo Linux", &[]).0,
            "gentoo"
        );
    }

    #[test]
    fn requested_distributions_classify_to_native_families() {
        for (id, likes, family) in [
            ("ubuntu", "debian", "debian"),
            ("debian", "", "debian"),
            ("linuxmint", "ubuntu debian", "debian"),
            ("pop", "ubuntu debian", "debian"),
            ("arch", "", "arch"),
            ("manjaro", "arch", "arch"),
            ("endeavouros", "arch", "arch"),
            ("fedora", "", "fedora"),
            ("rhel", "fedora", "fedora"),
            ("rocky", "rhel fedora", "fedora"),
            ("almalinux", "rhel fedora", "fedora"),
            ("opensuse-tumbleweed", "suse", "suse"),
            ("alpine", "", "alpine"),
            ("void", "", "void"),
            ("gentoo", "", "gentoo"),
            ("nixos", "", "nixos"),
            ("slackware", "", "slackware"),
        ] {
            assert_eq!(
                super::classify_distro(
                    id,
                    id,
                    &likes
                        .split_whitespace()
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                )
                .0,
                family,
                "{id}"
            );
        }
    }

    #[test]
    fn windows_build_parser_distinguishes_version_thresholds() {
        assert_eq!(
            super::parse_windows_build("CurrentBuildNumber    REG_SZ    22631\n"),
            Some(22631)
        );
        assert_eq!(
            super::parse_windows_build("CurrentBuildNumber    REG_SZ    19045\n"),
            Some(19045)
        );
        assert_eq!(super::parse_windows_build("missing"), None);
    }
}
