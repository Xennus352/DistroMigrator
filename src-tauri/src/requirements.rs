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
    match name {
        "winget" => env::var_os("LOCALAPPDATA")
            .map(|root| {
                PathBuf::from(root)
                    .join("Microsoft")
                    .join("WindowsApps")
                    .join("winget.exe")
            })
            .filter(|path| path.is_file()),
        "scoop" => env::var_os("USERPROFILE").and_then(|root| {
            let shims = PathBuf::from(root).join("scoop").join("shims");
            ["scoop.cmd", "scoop.ps1", "scoop.exe"]
                .iter()
                .map(|file| shims.join(file))
                .find(|path| path.is_file())
        }),
        "choco" => env::var_os("ProgramData")
            .map(|root| {
                PathBuf::from(root)
                    .join("chocolatey")
                    .join("bin")
                    .join("choco.exe")
            })
            .filter(|path| path.is_file()),
        _ => None,
    }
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
            "User-level package manager for developer CLI tools; installs into your user profile with your permission.",
            false,
        ),
        (
            "choco",
            "Chocolatey",
            "System package manager for Windows; installs with Administrator UAC permission.",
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
                "Ready to scan and manage packages.".into()
            } else {
                detail.into()
            },
            installable: true,
            install_hint: if id == "choco" {
                "Requests Windows Administrator UAC permission to install from community.chocolatey.org.".into()
            } else if id == "scoop" {
                "Installs into your user profile from get.scoop.sh (no Administrator required).".into()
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
    let contents = std::fs::read_to_string("/etc/os-release").ok()?;
    let id = linux_distro_id();
    let like = contents
        .lines()
        .find_map(|line| line.strip_prefix("ID_LIKE="))
        .unwrap_or_default()
        .trim_matches('"')
        .to_ascii_lowercase();
    let matches_family = |ids: &[&str], related: &[&str]| {
        ids.contains(&id.as_str())
            || like
                .split_whitespace()
                .any(|candidate| related.contains(&candidate))
    };
    let candidate = if matches_family(&["arch", "manjaro", "endeavouros", "blackarch"], &["arch"]) {
        ("pacman", vec!["-S", "--needed", "--noconfirm"])
    } else if matches_family(
        &["debian", "ubuntu", "linuxmint", "pop", "kali", "parrot"],
        &["debian", "ubuntu"],
    ) {
        ("apt-get", vec!["install", "-y"])
    } else if matches_family(
        &["fedora", "rhel", "rocky", "almalinux", "centos"],
        &["fedora", "rhel", "centos"],
    ) {
        ("dnf", vec!["install", "-y"])
    } else if id.starts_with("opensuse")
        || like.split_whitespace().any(|candidate| candidate == "suse")
    {
        ("zypper", vec!["--non-interactive", "install"])
    } else if id == "alpine" {
        ("apk", vec!["add"])
    } else if id == "void" && command_exists("xbps-install") {
        ("xbps-install", vec!["-S", "-y"])
    } else if id == "gentoo" && command_exists("emerge") {
        ("emerge", vec!["--ask=n", "--noreplace"])
    } else {
        return None;
    };
    command_exists(candidate.0).then_some(candidate)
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
        ("nix", "Nix user profiles"),
        ("installpkg", "Slackware pkgtools"),
    ];
    let native = linux_package_manager().map(|(name, _)| name).or_else(|| {
        match linux_distro_id().as_str() {
            "void" => Some("xbps-install"),
            "gentoo" => Some("emerge"),
            "nixos" => Some("nix"),
            "slackware" => Some("installpkg"),
            _ => None,
        }
    });
    let core = core_managers
        .iter()
        .find(|(executable, _)| native == Some(*executable) && command_exists(executable));

    if let Some((executable, name)) = core {
        let version = probe_version(executable, &["--version"]).await;
        requirements.push(RequirementInfo {
            id: "system-package-manager".into(),
            name: format!("{name} (system package manager)"),
            category: "runtime".into(),
            required: true,
            installed: true,
            version: version.unwrap_or_default(),
            detail: if *executable == "installpkg" {
                "Used for installed-package inventory; restore requires a matching local archive."
                    .into()
            } else {
                "Used to scan installed packages and install selected packages.".into()
            },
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

    let pkexec = probe_version("pkexec", &["--version"]).await;
    requirements.push(RequirementInfo {
        id: "pkexec".into(),
        name: "Polkit (pkexec)".into(),
        category: "runtime".into(),
        required: true,
        installed: pkexec.is_some(),
        version: pkexec.unwrap_or_default(),
        detail: "Required to authorize system package installations (apt, pacman, dnf) safely without running the app as root.".into(),
        installable: false,
        install_hint: "Install polkit / policykit-1 from your distribution's package manager.".into(),
        auto_install: false,
    });

    let curl = probe_version("curl", &["--version"]).await;
    requirements.push(RequirementInfo {
        id: "curl".into(),
        name: "cURL".into(),
        category: "runtime".into(),
        required: false,
        installed: curl.is_some(),
        version: curl.unwrap_or_default(),
        detail: "Enables optional online cross-OS package mapping (Repology) fallback during restore.".into(),
        installable: false,
        install_hint: "Install curl from your distribution's package manager to enable online cross-OS fallback.".into(),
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
        installable: false,
        install_hint: "Install manually from the official Homebrew instructions after review."
            .into(),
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
    let script = "$ErrorActionPreference='Stop'; $path=Join-Path $env:TEMP 'MicrosoftEdgeWebview2Setup.exe'; Invoke-WebRequest -UseBasicParsing 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $path; $signature=Get-AuthenticodeSignature -FilePath $path; if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'Microsoft Corporation') { throw 'WebView2 installer signature is not valid for Microsoft Corporation' }; $process=Start-Process -FilePath $path -ArgumentList '/silent','/install' -Wait -PassThru; exit $process.ExitCode";
    let (command_success, output) = run_command("powershell", &ps_args(script), 600).await?;
    let success = command_success && webview2_version().await.is_some();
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
    let script = "$ErrorActionPreference='Stop'; $path=Join-Path $env:TEMP 'winget.msixbundle'; Invoke-WebRequest -UseBasicParsing 'https://aka.ms/getwinget' -OutFile $path; $signature=Get-AuthenticodeSignature -FilePath $path; if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'Microsoft Corporation') { throw 'WinGet installer signature is not valid for Microsoft Corporation' }; Add-AppxPackage -Path $path; exit 0";
    let (command_success, output) = run_command("powershell", &ps_args(script), 600).await?;
    let success = if command_success {
        if let Some(path) = windows_program("winget") {
            probe_version_path(&path, &["--version"]).await.is_some()
        } else {
            false
        }
    } else {
        false
    };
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
    // Write installer to a temp .ps1 file and invoke with -RunAsAdmin so Scoop installs cleanly
    // whether the user is standard or Administrator, with zero interactive prompts.
    let script = concat!(
        "$ErrorActionPreference='Stop'; ",
        "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; ",
        "try { Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser -Force } catch {}; ",
        "$installer = Join-Path $env:TEMP 'dm-scoop-install.ps1'; ",
        "Invoke-WebRequest -UseBasicParsing -Uri 'https://get.scoop.sh' -OutFile $installer; ",
        "& $installer -RunAsAdmin; ",
        "Remove-Item -Path $installer -Force -ErrorAction SilentlyContinue; ",
        "exit 0"
    );
    let (command_success, output) = run_command("powershell", &ps_args(script), 600).await?;
    let success = command_success && windows_program("scoop").is_some();
    Ok(result(
        "scoop",
        success,
        if success {
            "Scoop installed and ready in your user profile."
        } else {
            "Scoop installation did not complete. Check your network connection and retry."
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
    // Write a self-contained temp .ps1 script and run it elevated via Windows UAC (-Verb RunAs)
    // to avoid nested-quote escaping errors and cleanly prompt for Administrator permission.
    let script = concat!(
        "$ErrorActionPreference='Stop'; ",
        "$installer = Join-Path $env:TEMP 'dm-choco-install.ps1'; ",
        "$body = @'\n",
        "$ErrorActionPreference = 'Stop'\n",
        "[System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072\n",
        "Set-ExecutionPolicy Bypass -Scope Process -Force\n",
        "Invoke-Expression ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))\n",
        "'@; ",
        "Set-Content -Path $installer -Value $body -Encoding UTF8; ",
        "try { ",
        "$p = Start-Process -FilePath 'powershell.exe' -Verb RunAs -Wait -PassThru -ArgumentList @('-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File',$installer); ",
        "exit $p.ExitCode ",
        "} finally { ",
        "Remove-Item -Path $installer -Force -ErrorAction SilentlyContinue ",
        "}"
    );
    let (command_success, output) = run_command("powershell", &ps_args(script), 600).await?;
    let success = command_success && windows_program("choco").is_some();
    Ok(result(
        "choco",
        success,
        if success {
            "Chocolatey installed with Administrator permission and is ready."
        } else {
            "Chocolatey installation was cancelled or failed. Approve the Windows UAC prompt, check network access, and retry."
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
        remote_ok,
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
        enabled,
        if enabled {
            "Snap installed and snapd.socket enabled."
        } else {
            "snapd was installed, but snapd.socket could not be enabled. Review the output and enable the service manually."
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
    Ok(result(
        "brew",
        false,
        "Homebrew setup requires a manually reviewed installer. Automatic download-and-execute is disabled.",
        "",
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
