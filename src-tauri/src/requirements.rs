use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use tokio::time::timeout;

#[cfg(windows)]
use std::env;

#[cfg(target_os = "linux")]
use crate::system::command_exists;
use crate::system::resolve_executable;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequirementInfo {
    pub id: String,
    pub name: String,
    pub category: String,
    pub required: bool,
    pub installed: bool,
    pub version: String,
    pub detail: String,
    pub installable: bool,
    pub install_hint: String,
    pub auto_install: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequirementInstallResult {
    pub id: String,
    pub success: bool,
    pub message: String,
    pub output: String,
}

fn result(
    id: &str,
    success: bool,
    message: impl Into<String>,
    output: impl Into<String>,
) -> RequirementInstallResult {
    RequirementInstallResult {
        id: id.to_string(),
        success,
        message: message.into(),
        output: output.into(),
    }
}

fn resolve_program(name: &str) -> PathBuf {
    if let Some(path) = resolve_executable(name) {
        return path;
    }

    #[cfg(windows)]
    if name.eq_ignore_ascii_case("powershell") {
        if let Some(root) = env::var_os("SystemRoot") {
            let path = PathBuf::from(root)
                .join("System32")
                .join("WindowsPowerShell")
                .join("v1.0")
                .join("powershell.exe");
            if path.is_file() {
                return path;
            }
        }
    }

    PathBuf::from(name)
}

async fn probe_version_path(path: &Path, args: &[&str]) -> Option<String> {
    let output = timeout(
        Duration::from_secs(8),
        crate::process::command(path)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .output(),
    )
    .await
    .ok()?
    .ok()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let text = if stdout.trim().is_empty() {
        stderr
    } else {
        stdout
    };

    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(ToOwned::to_owned)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
async fn probe_version(program: &str, args: &[&str]) -> Option<String> {
    probe_version_path(&resolve_program(program), args).await
}

async fn run_command(
    program: &str,
    args: &[String],
    timeout_secs: u64,
) -> Result<(bool, String), String> {
    let path = resolve_program(program);
    let output = timeout(
        Duration::from_secs(timeout_secs),
        crate::process::command(&path)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .output(),
    )
    .await
    .map_err(|_| format!("`{program}` did not finish within {timeout_secs} seconds."))?
    .map_err(|error| format!("Could not start `{program}`: {error}"))?;

    let mut text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !stderr.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    if text.len() > 6000 {
        text.truncate(6000);
        text.push_str("\n…");
    }

    Ok((output.status.success(), text))
}

#[cfg(windows)]
fn ps_args(script: &str) -> Vec<String> {
    vec![
        "-NoProfile".into(),
        "-NonInteractive".into(),
        "-ExecutionPolicy".into(),
        "Bypass".into(),
        "-Command".into(),
        script.into(),
    ]
}

fn supported_requirement(id: &str) -> bool {
    matches!(
        id,
        "webview2" | "winget" | "scoop" | "choco" | "flatpak" | "snap" | "brew"
    )
}

#[cfg(windows)]
fn known_windows_program(name: &str) -> Option<PathBuf> {
    let candidate = match name {
        "winget" => env::var_os("LOCALAPPDATA").map(|root| {
            PathBuf::from(root)
                .join("Microsoft")
                .join("WindowsApps")
                .join("winget.exe")
        }),
        "scoop" => env::var_os("USERPROFILE").map(|root| {
            PathBuf::from(root)
                .join("scoop")
                .join("shims")
                .join("scoop.cmd")
        }),
        "choco" => env::var_os("ProgramData").map(|root| {
            PathBuf::from(root)
                .join("chocolatey")
                .join("bin")
                .join("choco.exe")
        }),
        _ => None,
    };

    candidate.filter(|path| path.is_file())
}

#[cfg(windows)]
fn windows_program(name: &str) -> Option<PathBuf> {
    resolve_executable(name).or_else(|| known_windows_program(name))
}

#[cfg(windows)]
async fn webview2_version() -> Option<String> {
    const GUID: &str = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    let keys = [
        format!("HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{GUID}"),
        format!("HKLM\\SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\{GUID}"),
        format!("HKCU\\Software\\Microsoft\\EdgeUpdate\\Clients\\{GUID}"),
    ];

    for key in keys {
        let Ok(output) = crate::process::command("reg")
            .args(["query", &key, "/v", "pv"])
            .stdin(Stdio::null())
            .output()
            .await
        else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&output.stdout);
        if let Some(version) = text
            .lines()
            .find(|line| line.contains("REG_SZ"))
            .and_then(|line| line.split_whitespace().last())
            .filter(|value| !value.is_empty())
        {
            return Some(version.to_string());
        }
    }

    None
}

#[cfg(windows)]
async fn windows_requirements() -> Vec<RequirementInfo> {
    let mut requirements = Vec::new();
    let webview2 = webview2_version().await;
    requirements.push(RequirementInfo {
        id: "webview2".into(),
        name: "Microsoft Edge WebView2 Runtime".into(),
        category: "runtime".into(),
        required: true,
        installed: webview2.is_some(),
        version: webview2.clone().unwrap_or_default(),
        detail: if webview2.is_some() {
            "The runtime that renders the DistroMigrator window.".into()
        } else {
            "Missing. The Windows installer installs it automatically; use Install to repair it."
                .into()
        },
        installable: true,
        install_hint: "Downloads the official Microsoft bootstrapper and runs it silently.".into(),
        auto_install: false,
    });

    let managers = [
        (
            "winget",
            "WinGet",
            "Microsoft's package manager, installed per-user from the official App Installer bundle.",
            true,
        ),
        (
            "scoop",
            "Scoop",
            "User-level package manager, installed from the official get.scoop.sh script.",
            true,
        ),
        (
            "choco",
            "Chocolatey",
            "System package manager. Installation asks for administrator approval (UAC).",
            false,
        ),
    ];

    for (id, name, detail, auto_install) in managers {
        let path = windows_program(id);
        let version = match &path {
            Some(path) => probe_version_path(path, &["--version"]).await,
            None => None,
        };
        let installed = path.is_some();
        requirements.push(RequirementInfo {
            id: id.into(),
            name: name.into(),
            category: "package-manager".into(),
            required: false,
            installed,
            version: version.unwrap_or_default(),
            detail: if installed {
                "Ready to scan and install packages.".into()
            } else {
                detail.into()
            },
            installable: true,
            install_hint: if id == "choco" {
                "Runs the official Chocolatey installer with administrator approval.".into()
            } else {
                "Installs into your user profile; no administrator approval is needed.".into()
            },
            auto_install,
        });
    }

    requirements
}

#[cfg(target_os = "linux")]
fn running_as_root() -> bool {
    std::process::Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|value| value.trim().parse::<u32>().ok())
        .map(|uid| uid == 0)
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn passwordless_sudo() -> bool {
    std::process::Command::new("sudo")
        .args(["-n", "true"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn linux_distro_id() -> String {
    std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|contents| {
            contents.lines().find_map(|line| {
                line.strip_prefix("ID=")
                    .map(|value| value.trim().trim_matches('"').to_lowercase())
            })
        })
        .unwrap_or_default()
}

#[cfg(target_os = "linux")]
fn linux_package_manager() -> Option<(&'static str, Vec<&'static str>)> {
    if command_exists("apt-get") {
        Some(("apt-get", vec!["install", "-y"]))
    } else if command_exists("dnf") {
        Some(("dnf", vec!["install", "-y"]))
    } else if command_exists("pacman") {
        Some(("pacman", vec!["-S", "--needed", "--noconfirm"]))
    } else if command_exists("zypper") {
        Some(("zypper", vec!["--non-interactive", "install"]))
    } else if command_exists("apk") {
        Some(("apk", vec!["add"]))
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn elevate(command: &[String]) -> Option<(String, Vec<String>)> {
    let executable = command.first()?.clone();
    let arguments = command[1..].to_vec();

    if running_as_root() {
        return Some((executable, arguments));
    }

    if command_exists("pkexec") {
        let mut args = vec![executable];
        args.extend(arguments);
        return Some(("pkexec".into(), args));
    }

    if command_exists("sudo") && passwordless_sudo() {
        let mut args = vec!["-n".into(), executable];
        args.extend(arguments);
        return Some(("sudo".into(), args));
    }

    None
}

#[cfg(target_os = "linux")]
fn display_command(command: &[String]) -> String {
    command
        .iter()
        .map(|part| {
            if part.chars().any(char::is_whitespace) {
                format!("'{part}'")
            } else {
                part.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(target_os = "linux")]
async fn linux_requirements() -> Vec<RequirementInfo> {
    let mut requirements = Vec::new();

    let core_managers = [
        ("apt-get", "APT"),
        ("dnf", "DNF"),
        ("pacman", "Pacman"),
        ("zypper", "Zypper"),
        ("apk", "apk"),
        ("xbps-install", "XBPS"),
        ("emerge", "Portage"),
    ];
    let core = core_managers
        .iter()
        .find(|(executable, _)| command_exists(executable));

    if let Some((executable, name)) = core {
        let version = probe_version(executable, &["--version"]).await;
        requirements.push(RequirementInfo {
            id: "system-package-manager".into(),
            name: format!("{name} (system package manager)"),
            category: "runtime".into(),
            required: true,
            installed: true,
            version: version.unwrap_or_default(),
            detail: "Used to scan installed packages and install selected packages.".into(),
            installable: false,
            install_hint: String::new(),
            auto_install: false,
        });
    } else {
        requirements.push(RequirementInfo {
            id: "system-package-manager".into(),
            name: "System package manager".into(),
            category: "runtime".into(),
            required: true,
            installed: false,
            version: String::new(),
            detail: "No supported system package manager was found on PATH.".into(),
            installable: false,
            install_hint: "Install your distribution's package manager, then rescan.".into(),
            auto_install: false,
        });
    }

    let flatpak = probe_version("flatpak", &["--version"]).await;
    requirements.push(RequirementInfo {
        id: "flatpak".into(),
        name: "Flatpak".into(),
        category: "package-manager".into(),
        required: false,
        installed: flatpak.is_some(),
        version: flatpak.unwrap_or_default(),
        detail: "Optional cross-distribution package manager. The install button also configures the Flathub remote.".into(),
        installable: linux_package_manager().is_some(),
        install_hint: "Installs the flatpak package with administrator approval and adds the Flathub remote.".into(),
        auto_install: false,
    });

    let distro = linux_distro_id();
    let snap_supported = !matches!(distro.as_str(), "arch" | "blackarch" | "alpine");
    let snap = probe_version("snap", &["--version"]).await;
    requirements.push(RequirementInfo {
        id: "snap".into(),
        name: "Snap".into(),
        category: "package-manager".into(),
        required: false,
        installed: snap.is_some(),
        version: snap.unwrap_or_default(),
        detail: if snap_supported {
            "Optional cross-distribution package manager.".into()
        } else {
            "Snap is not available in the official repositories for this distribution.".into()
        },
        installable: snap_supported && linux_package_manager().is_some(),
        install_hint: "Installs snapd with administrator approval and enables the snapd socket."
            .into(),
        auto_install: false,
    });

    requirements
}

#[cfg(target_os = "macos")]
async fn macos_requirements() -> Vec<RequirementInfo> {
    let brew = probe_version("brew", &["--version"]).await;
    vec![RequirementInfo {
        id: "brew".into(),
        name: "Homebrew".into(),
        category: "package-manager".into(),
        required: false,
        installed: brew.is_some(),
        version: brew.unwrap_or_default(),
        detail: "Optional package manager for macOS.".into(),
        installable: true,
        install_hint: "Runs the official Homebrew install script.".into(),
        auto_install: false,
    }]
}

pub async fn check_requirements() -> Vec<RequirementInfo> {
    let mut requirements = Vec::new();

    #[cfg(windows)]
    requirements.extend(windows_requirements().await);

    #[cfg(target_os = "linux")]
    requirements.extend(linux_requirements().await);

    #[cfg(target_os = "macos")]
    requirements.extend(macos_requirements().await);

    requirements
}

#[cfg(windows)]
async fn install_webview2() -> Result<RequirementInstallResult, String> {
    let script = "$ErrorActionPreference='Stop'; $path=Join-Path $env:TEMP 'MicrosoftEdgeWebview2Setup.exe'; Invoke-WebRequest -UseBasicParsing 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $path; $process=Start-Process -FilePath $path -ArgumentList '/silent','/install' -Wait -PassThru; exit $process.ExitCode";
    let (success, output) = run_command("powershell", &ps_args(script), 600).await?;
    Ok(result(
        "webview2",
        success,
        if success {
            "WebView2 Runtime installed or repaired."
        } else {
            "The WebView2 installer reported a failure."
        },
        output,
    ))
}

#[cfg(not(windows))]
async fn install_webview2() -> Result<RequirementInstallResult, String> {
    Err("WebView2 is only available on Windows.".into())
}

#[cfg(windows)]
async fn install_winget() -> Result<RequirementInstallResult, String> {
    let script = "$ErrorActionPreference='Stop'; $path=Join-Path $env:TEMP 'winget.msixbundle'; Invoke-WebRequest -UseBasicParsing 'https://aka.ms/getwinget' -OutFile $path; Add-AppxPackage -Path $path; exit 0";
    let (success, output) = run_command("powershell", &ps_args(script), 600).await?;
    Ok(result(
        "winget",
        success,
        if success {
            "WinGet installed."
        } else {
            "WinGet could not be installed automatically. Install App Installer from the Microsoft Store."
        },
        output,
    ))
}

#[cfg(not(windows))]
async fn install_winget() -> Result<RequirementInstallResult, String> {
    Err("WinGet is only available on Windows.".into())
}

#[cfg(windows)]
async fn install_scoop() -> Result<RequirementInstallResult, String> {
    let script = "$ErrorActionPreference='Stop'; Invoke-Expression (New-Object System.Net.WebClient).DownloadString('https://get.scoop.sh')";
    let (success, output) = run_command("powershell", &ps_args(script), 600).await?;
    Ok(result(
        "scoop",
        success,
        if success {
            "Scoop installed. Restart DistroMigrator if it is not detected immediately."
        } else {
            "Scoop could not be installed."
        },
        output,
    ))
}

#[cfg(not(windows))]
async fn install_scoop() -> Result<RequirementInstallResult, String> {
    Err("Scoop is only available on Windows.".into())
}

#[cfg(windows)]
async fn install_choco() -> Result<RequirementInstallResult, String> {
    const SCRIPT: &str = r#"$ErrorActionPreference='Stop'
Set-ExecutionPolicy Bypass -Scope Process -Force
[System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072
Invoke-Expression ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))
"#;

    let path = env::temp_dir().join("distromigrator-install-choco.ps1");
    std::fs::write(&path, SCRIPT)
        .map_err(|error| format!("Could not write the Chocolatey installer script: {error}"))?;
    let escaped = path.to_string_lossy().replace('\'', "''");
    let command = format!(
        "$ErrorActionPreference='Stop'; $process=Start-Process -FilePath 'powershell.exe' -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ArgumentList '-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File','{escaped}'; exit $process.ExitCode"
    );
    let outcome = run_command("powershell", &ps_args(&command), 900).await;
    let _ = std::fs::remove_file(&path);
    let (success, output) = outcome?;

    Ok(result(
        "choco",
        success,
        if success {
            "Chocolatey installed."
        } else {
            "Chocolatey could not be installed. Administrator approval may have been declined."
        },
        output,
    ))
}

#[cfg(not(windows))]
async fn install_choco() -> Result<RequirementInstallResult, String> {
    Err("Chocolatey is only available on Windows.".into())
}

#[cfg(target_os = "linux")]
async fn install_flatpak() -> Result<RequirementInstallResult, String> {
    let Some((manager, install_args)) = linux_package_manager() else {
        return Ok(result(
            "flatpak",
            false,
            "No supported system package manager was found.",
            "",
        ));
    };

    let mut command = vec![manager.to_string()];
    command.extend(install_args.iter().map(|argument| argument.to_string()));
    command.push("flatpak".into());

    let Some((program, arguments)) = elevate(&command) else {
        return Ok(result(
            "flatpak",
            false,
            format!(
                "Administrator permission is required. Run: {}",
                display_command(&command)
            ),
            "",
        ));
    };

    let (success, output) = run_command(&program, &arguments, 900).await?;
    if !success {
        return Ok(result(
            "flatpak",
            false,
            "The system package manager could not install Flatpak.",
            output,
        ));
    }

    let remote = vec![
        "flatpak".into(),
        "remote-add".into(),
        "--if-not-exists".into(),
        "--system".into(),
        "flathub".into(),
        "https://flathub.org/repo/flathub.flatpakrepo".into(),
    ];
    let (remote_ok, remote_output) = match elevate(&remote) {
        Some((program, arguments)) => run_command(&program, &arguments, 300)
            .await
            .unwrap_or((false, "Could not run flatpak remote-add.".into())),
        None => (
            false,
            "Administrator permission is required to add the Flathub remote.".into(),
        ),
    };

    let message = if remote_ok {
        "Flatpak installed and the Flathub remote configured."
    } else {
        "Flatpak installed, but the Flathub remote could not be configured. Add it manually with: flatpak remote-add --if-not-exists --system flathub https://flathub.org/repo/flathub.flatpakrepo"
    };

    Ok(result(
        "flatpak",
        true,
        message,
        format!("{output}\n{remote_output}"),
    ))
}

#[cfg(not(target_os = "linux"))]
async fn install_flatpak() -> Result<RequirementInstallResult, String> {
    Err("Flatpak is only supported on Linux.".into())
}

#[cfg(target_os = "linux")]
async fn install_snap() -> Result<RequirementInstallResult, String> {
    let distro = linux_distro_id();
    if matches!(distro.as_str(), "arch" | "blackarch" | "alpine") {
        return Ok(result(
            "snap",
            false,
            "Snap is not available in the official repositories for this distribution.",
            "Install snapd from the AUR or your distribution's documentation, then rescan.",
        ));
    }

    let Some((manager, install_args)) = linux_package_manager() else {
        return Ok(result(
            "snap",
            false,
            "No supported system package manager was found.",
            "",
        ));
    };

    let mut command = vec![manager.to_string()];
    command.extend(install_args.iter().map(|argument| argument.to_string()));
    command.push("snapd".into());

    let Some((program, arguments)) = elevate(&command) else {
        return Ok(result(
            "snap",
            false,
            format!(
                "Administrator permission is required. Run: {}",
                display_command(&command)
            ),
            "",
        ));
    };

    let (success, output) = run_command(&program, &arguments, 900).await?;
    if !success {
        return Ok(result(
            "snap",
            false,
            "The system package manager could not install snapd.",
            output,
        ));
    }

    let enable = vec![
        "systemctl".into(),
        "enable".into(),
        "--now".into(),
        "snapd.socket".into(),
    ];
    let (enabled, enable_output) = match elevate(&enable) {
        Some((program, arguments)) => run_command(&program, &arguments, 120)
            .await
            .unwrap_or((false, "Could not enable snapd.socket.".into())),
        None => (false, "Could not enable snapd.socket.".into()),
    };

    Ok(result(
        "snap",
        true,
        if enabled {
            "Snap installed and snapd.socket enabled."
        } else {
            "Snap installed. Enable the service with: sudo systemctl enable --now snapd.socket"
        },
        format!("{output}\n{enable_output}"),
    ))
}

#[cfg(not(target_os = "linux"))]
async fn install_snap() -> Result<RequirementInstallResult, String> {
    Err("Snap is only supported on Linux.".into())
}

#[cfg(target_os = "macos")]
async fn install_brew() -> Result<RequirementInstallResult, String> {
    let script = "/bin/bash -c \"$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"";
    let (success, output) = run_command("/bin/bash", &["-c".into(), script.into()], 1200).await?;
    Ok(result(
        "brew",
        success,
        if success {
            "Homebrew installed."
        } else {
            "Homebrew could not be installed."
        },
        output,
    ))
}

#[cfg(not(target_os = "macos"))]
async fn install_brew() -> Result<RequirementInstallResult, String> {
    Err("Homebrew is only available on macOS.".into())
}

pub async fn install_requirement(id: &str) -> Result<RequirementInstallResult, String> {
    if !supported_requirement(id) {
        return Err(format!("Unknown requirement `{id}`."));
    }

    match id {
        "webview2" => install_webview2().await,
        "winget" => install_winget().await,
        "scoop" => install_scoop().await,
        "choco" => install_choco().await,
        "flatpak" => install_flatpak().await,
        "snap" => install_snap().await,
        "brew" => install_brew().await,
        _ => unreachable!("the allowlist above covers every branch"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_requirements_are_supported() {
        for id in [
            "webview2", "winget", "scoop", "choco", "flatpak", "snap", "brew",
        ] {
            assert!(supported_requirement(id), "{id} should be supported");
        }
    }

    #[test]
    fn unknown_requirements_are_rejected() {
        for id in ["", "apt", "rm -rf /", "../winget", "WINGET"] {
            assert!(!supported_requirement(id), "{id} should be rejected");
        }
    }
}
