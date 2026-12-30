use std::{
    process::Stdio,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use tauri::Emitter;
use tokio::io::AsyncReadExt;
use tokio::sync::Mutex;

#[derive(Default)]
pub struct InstallCoordinator {
    active: Mutex<Option<(String, Arc<AtomicBool>)>>,
}

impl InstallCoordinator {
    pub async fn begin(&self, job_id: &str) -> Result<Arc<AtomicBool>, String> {
        let mut active = self.active.lock().await;
        if active.is_some() {
            return Err("Another installation is already running.".into());
        }
        let cancel = Arc::new(AtomicBool::new(false));
        *active = Some((job_id.to_string(), cancel.clone()));
        Ok(cancel)
    }

    pub async fn finish(&self, job_id: &str) {
        let mut active = self.active.lock().await;
        if active.as_ref().is_some_and(|(id, _)| id == job_id) {
            *active = None;
        }
    }

    pub async fn cancel(&self, job_id: &str) -> Result<(), String> {
        let active = self.active.lock().await;
        let (_, flag) = active
            .as_ref()
            .filter(|(id, _)| id == job_id)
            .ok_or("No matching installation is running.")?;
        flag.store(true, Ordering::SeqCst);
        Ok(())
    }
}

#[cfg(unix)]
use crate::system::command_exists;
use crate::{
    models::{CommandPreview, InstallProgress, InstallRequest, InstallSummary, PackageInstallSpec},
    system::resolve_executable,
};

fn valid_version(version: &str) -> bool {
    !version.is_empty()
        && !version.starts_with('-')
        && version.len() <= 128
        && version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+' | ':' | '~'))
}

fn valid_winget_version(version: &str) -> bool {
    if !valid_version(version) {
        return false;
    }
    // Reject Linux/Debian/RPM distro-specific version strings (e.g. 7:8.0.1-3ubuntu2, 4.2.3-2ubuntu2, 1.0+dfsg)
    if version.contains([':', '~', '+']) {
        return false;
    }
    let lower = version.to_ascii_lowercase();
    if ["ubuntu", "debian", "dfsg", "build", "deb", ".fc", ".el"]
        .iter()
        .any(|marker| lower.contains(marker))
    {
        return false;
    }
    version
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn valid_package_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name.len() <= 256
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '.' | '_' | '-' | '+' | ':' | '@' | '/')
        })
}

fn valid_package_for_manager(manager: &str, name: &str) -> bool {
    if !valid_package_name(name) {
        return false;
    }
    match manager {
        "emerge" => name.split_once('/').is_some_and(|(category, package)| {
            !category.is_empty()
                && !package.is_empty()
                && !package.contains('/')
                && !name.contains(['@', ':'])
                && category != "."
                && category != ".."
                && package != "."
                && package != ".."
        }),
        "nix" => {
            name.len() <= 128
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '+'))
        }
        "winget" => {
            name.contains('.')
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
        }
        "apt" | "dnf" | "zypper" | "apk" | "pacman" | "yay" | "paru" | "xbps" | "choco"
        | "slackware-local" => !name.contains(['@', '/']),
        "scoop" => {
            name.len() <= 128
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '/' | '@'))
        }
        _ => true,
    }
}

fn quote_argument(argument: &str) -> String {
    if argument.chars().all(|character| {
        character.is_ascii_alphanumeric()
            || matches!(character, '.' | '_' | '-' | '+' | ':' | '@' | '/')
    }) {
        argument.to_string()
    } else {
        format!("'{}'", argument.replace('\'', "'\\''"))
    }
}

#[cfg(unix)]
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

fn command_plan(manager: &str, packages: &[String]) -> Result<Vec<Vec<String>>, String> {
    let mut plan = Vec::new();

    match manager {
        "apt" => {
            let mut args = vec!["install".into(), "-y".into()];
            args.extend(packages.iter().cloned());
            plan.push(args);
        }
        "dnf" => {
            let mut args = vec!["install".into(), "-y".into()];
            args.extend(packages.iter().cloned());
            plan.push(args);
        }
        "zypper" => {
            let mut args = vec!["--non-interactive".into(), "install".into()];
            args.extend(packages.iter().cloned());
            plan.push(args);
        }
        "apk" => {
            let mut args = vec!["add".into()];
            args.extend(packages.iter().cloned());
            plan.push(args);
        }
        "xbps" => {
            let mut args = vec!["-S".into(), "-y".into()];
            args.extend(packages.iter().cloned());
            plan.push(args);
        }
        "emerge" => {
            let mut args = vec!["--ask=n".into(), "--noreplace".into()];
            args.extend(packages.iter().cloned());
            plan.push(args);
        }
        "nix" => {
            for package in packages {
                plan.push(vec![
                    "profile".into(),
                    "install".into(),
                    format!("nixpkgs#{package}"),
                ]);
            }
        }
        "slackware-local" => {
            for package in packages {
                let archive = crate::packages::slackware_archive_for(package).ok_or_else(|| {
                    format!("No local Slackware archive was found for `{package}`.")
                })?;
                plan.push(vec![archive.to_string_lossy().into_owned()]);
            }
        }
        "pacman" => {
            let mut args = vec!["-S".into(), "--needed".into(), "--noconfirm".into()];
            args.extend(packages.iter().cloned());
            plan.push(args);
        }
        "yay" | "paru" => {
            let mut args = vec!["-S".into(), "--needed".into(), "--noconfirm".into()];
            args.extend(packages.iter().cloned());
            plan.push(args);
        }
        "flatpak" => {
            for package in packages {
                plan.push(vec![
                    "install".into(),
                    "--noninteractive".into(),
                    package.clone(),
                ]);
            }
        }
        "snap" => {
            for package in packages {
                plan.push(vec!["install".into(), package.clone()]);
            }
        }
        "brew" => {
            for package in packages {
                plan.push(vec!["install".into(), package.clone()]);
            }
        }
        "winget" => {
            for package in packages {
                plan.push(vec![
                    "install".into(),
                    "--id".into(),
                    package.clone(),
                    "--exact".into(),
                    "--source".into(),
                    "winget".into(),
                    "--accept-source-agreements".into(),
                    "--accept-package-agreements".into(),
                    "--disable-interactivity".into(),
                ]);
            }
        }
        "scoop" => {
            for package in packages {
                plan.push(vec!["install".into(), package.clone()]);
            }
        }
        "choco" => {
            for package in packages {
                plan.push(vec!["install".into(), package.clone(), "-y".into()]);
            }
        }
        "pipx" => {
            for package in packages {
                plan.push(vec!["install".into(), package.clone()]);
            }
        }
        "cargo" => {
            for package in packages {
                plan.push(vec!["install".into(), package.clone()]);
            }
        }
        "uv" => {
            for package in packages {
                plan.push(vec!["tool".into(), "install".into(), package.clone()]);
            }
        }
        "npm" => {
            for package in packages {
                plan.push(vec!["install".into(), "--global".into(), package.clone()]);
            }
        }
        "pnpm" => {
            for package in packages {
                plan.push(vec!["add".into(), "--global".into(), package.clone()]);
            }
        }
        other => {
            return Err(format!(
                "Package manager `{other}` is not supported for installation."
            ));
        }
    }

    Ok(plan)
}

fn failed_summary(
    request: &InstallRequest,
    message: &str,
    exit_code: Option<i32>,
    verified: &[String],
) -> InstallSummary {
    InstallSummary {
        job_id: request.job_id.clone(),
        manager: request.manager.clone(),
        packages: request.packages.clone(),
        succeeded: false,
        exit_code,
        message: message.into(),
        verified_packages: verified.to_vec(),
        status: if !verified.is_empty() {
            "partial"
        } else if message == "Installation cancelled." {
            "cancelled"
        } else {
            "failed"
        }
        .into(),
    }
}

async fn verify_command(executable: &str, args: &[&str], expected: Option<&str>) -> bool {
    let Some(path) = resolve_executable(executable) else {
        return false;
    };
    if matches!(
        path.extension().and_then(|ext| ext.to_str()),
        Some("cmd" | "bat")
    ) {
        return false;
    }
    let mut command = crate::process::command(path);
    let output = tokio::time::timeout(Duration::from_secs(30), command.args(args).output()).await;
    match output {
        Ok(Ok(output)) if output.status.success() => expected.is_none_or(|name| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|line| line.split_whitespace().next() == Some(name))
        }),
        _ => false,
    }
}

async fn verify_node_global(executable: &str, name: &str) -> bool {
    let Some(path) = resolve_executable(executable) else {
        return false;
    };
    if matches!(
        path.extension().and_then(|ext| ext.to_str()),
        Some("cmd" | "bat")
    ) {
        return false;
    }
    let mut command = crate::process::command(path);
    let output = tokio::time::timeout(
        Duration::from_secs(30),
        command
            .args(["list", "--global", "--json", "--depth=0"])
            .output(),
    )
    .await;
    let Ok(Ok(output)) = output else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
        return false;
    };
    if executable == "npm" {
        value["dependencies"].get(name).is_some()
    } else {
        value.as_array().is_some_and(|entries| {
            entries
                .iter()
                .any(|entry| entry["dependencies"].get(name).is_some())
        })
    }
}

async fn verify_installed(manager: &str, name: &str) -> bool {
    match manager {
        "apt" => verify_command("dpkg-query", &["-W", "-f=${Status}", name], Some("install")).await,
        "dnf" | "zypper" => verify_command("rpm", &["-q", name], None).await,
        "pacman" | "yay" | "paru" => verify_command("pacman", &["-Q", name], None).await,
        "apk" => verify_command("apk", &["info", "-e", name], Some(name)).await,
        "xbps" => verify_command("xbps-query", &["-p", "pkgver", name], None).await,
        "emerge" => {
            let Some((category, package)) = name.split_once('/') else {
                return false;
            };
            let directory = std::path::Path::new("/var/db/pkg").join(category);
            std::fs::read_dir(directory).ok().is_some_and(|entries| {
                entries.flatten().any(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with(&format!("{package}-"))
                })
            })
        }
        "slackware-local" => {
            let database = if std::path::Path::new("/var/lib/pkgtools/packages").is_dir() {
                std::path::Path::new("/var/lib/pkgtools/packages")
            } else {
                std::path::Path::new("/var/log/packages")
            };
            crate::packages::scan_slackware_database(database)
                .is_ok_and(|records| records.iter().any(|record| record.name == name))
        }
        "nix" => {
            let Some(path) = resolve_executable("nix") else {
                return false;
            };
            let mut command = crate::process::command(path);
            let output = tokio::time::timeout(
                Duration::from_secs(30),
                command.args(["profile", "list", "--json"]).output(),
            )
            .await;
            matches!(output, Ok(Ok(ref output)) if output.status.success() && crate::packages::parse_nix_profile(&String::from_utf8_lossy(&output.stdout)).is_ok_and(|names| names.iter().any(|candidate| candidate == name)))
        }
        "winget" => {
            if let Some(path) = resolve_executable("winget") {
                let mut command = crate::process::command(path);
                let output = tokio::time::timeout(
                    Duration::from_secs(30),
                    command
                        .args([
                            "list",
                            "--id",
                            name,
                            "--exact",
                            "--accept-source-agreements",
                        ])
                        .output(),
                )
                .await;
                if let Ok(Ok(output)) = output
                    && output.status.success()
                    && String::from_utf8_lossy(&output.stdout)
                        .to_ascii_lowercase()
                        .contains(&name.to_ascii_lowercase())
                {
                    return true;
                }
            }
            crate::packages::scan_winget_packages()
                .await
                .is_ok_and(|names| {
                    names
                        .iter()
                        .any(|candidate| candidate.eq_ignore_ascii_case(name))
                })
        }
        "scoop" => {
            let Some(path) = resolve_executable("powershell") else {
                return false;
            };
            let mut command = crate::process::command(path);
            let output = tokio::time::timeout(
                Duration::from_secs(30),
                command
                    .args(["-NoProfile", "-NonInteractive", "-Command", "scoop export"])
                    .output(),
            )
            .await;
            matches!(output, Ok(Ok(ref output)) if output.status.success() && String::from_utf8_lossy(&output.stdout).to_ascii_lowercase().contains(&name.to_ascii_lowercase()))
        }
        "choco" => {
            let Some(path) = resolve_executable("choco") else {
                return false;
            };
            let mut command = crate::process::command(path);
            let output = tokio::time::timeout(
                Duration::from_secs(30),
                command.args(["list", "--limit-output"]).output(),
            )
            .await;
            matches!(output, Ok(Ok(ref output)) if output.status.success() && {
                String::from_utf8_lossy(&output.stdout).lines().any(|line| {
                    line.split_once('|')
                        .is_some_and(|(id, _)| id.eq_ignore_ascii_case(name))
                })
            })
        }
        "flatpak" => verify_command("flatpak", &["info", name], None).await,
        "snap" => verify_command("snap", &["list", name], None).await,
        "brew" => verify_command("brew", &["list", "--versions", name], Some(name)).await,
        "pipx" => verify_command("pipx", &["list", "--short"], Some(name)).await,
        "cargo" => verify_command("cargo", &["install", "--list"], Some(name)).await,
        "uv" => verify_command("uv", &["tool", "list"], Some(name)).await,
        "npm" | "pnpm" => verify_node_global(manager, name).await,
        _ => false,
    }
}

fn executable_for(manager: &str, args: &[String]) -> (String, Vec<String>) {
    if manager == "scoop" {
        let joined = args
            .iter()
            .map(|a| format!("'{}'", a.replace('\'', "''")))
            .collect::<Vec<_>>()
            .join(" ");
        return (
            "powershell".into(),
            vec![
                "-NoProfile".into(),
                "-NonInteractive".into(),
                "-ExecutionPolicy".into(),
                "Bypass".into(),
                "-Command".into(),
                format!("& scoop {joined}"),
            ],
        );
    }

    let executable = match manager {
        "apt" => "apt-get".to_string(),
        "xbps" => "xbps-install".to_string(),
        "slackware-local" => "installpkg".to_string(),
        _ => manager.to_string(),
    };
    let mut args = args.to_vec();

    #[cfg(unix)]
    if matches!(
        manager,
        "apt" | "dnf" | "pacman" | "zypper" | "apk" | "xbps" | "emerge" | "slackware-local"
    ) && !running_as_root()
        && command_exists("pkexec")
    {
        args.insert(0, executable.clone());
        return ("pkexec".into(), args);
    }

    // AUR helpers (yay/paru) must run as a regular user for makepkg, but need pkexec
    // for their final pacman -U privilege step since GUI installs have no TTY for sudo.
    #[cfg(unix)]
    if matches!(manager, "yay" | "paru") && !running_as_root() && command_exists("pkexec") {
        args.push("--sudo".into());
        args.push("pkexec".into());
        if manager == "yay" {
            args.push("--sudoflags".into());
            args.push(String::new());
        }
    }

    let _ = &mut args;
    (executable, args)
}

fn command_plan_with_specs(
    manager: &str,
    packages: &[String],
    specs: &[PackageInstallSpec],
) -> Result<Vec<Vec<String>>, String> {
    if specs.is_empty() {
        return command_plan(manager, packages);
    }
    let spec_map: std::collections::HashMap<&str, &PackageInstallSpec> = specs
        .iter()
        .map(|spec| (spec.name.as_str(), spec))
        .collect();
    let pinned_version = |pkg: &str| -> Option<String> {
        let spec = spec_map.get(pkg)?;
        if spec.use_latest {
            return None;
        }
        spec.version
            .as_deref()
            .map(str::trim)
            .filter(|v| valid_version(v))
            .map(ToOwned::to_owned)
    };
    let any_upgrade = specs.iter().any(|s| s.use_latest);

    let mut plan = Vec::new();
    match manager {
        "apt" => {
            let mut args = vec!["install".into(), "-y".into()];
            for pkg in packages {
                if let Some(ver) = pinned_version(pkg) {
                    args.push(format!("{pkg}={ver}"));
                } else {
                    args.push(pkg.clone());
                }
            }
            plan.push(args);
        }
        "dnf" => {
            let mut args = vec!["install".into(), "-y".into()];
            for pkg in packages {
                if let Some(ver) = pinned_version(pkg) {
                    args.push(format!("{pkg}-{ver}"));
                } else {
                    args.push(pkg.clone());
                }
            }
            plan.push(args);
        }
        "zypper" => {
            let mut args = vec!["--non-interactive".into(), "install".into()];
            for pkg in packages {
                if let Some(ver) = pinned_version(pkg) {
                    args.push(format!("{pkg}={ver}"));
                } else {
                    args.push(pkg.clone());
                }
            }
            plan.push(args);
        }
        "pacman" | "yay" | "paru" => {
            let mut args = vec!["-S".into()];
            if !any_upgrade {
                args.push("--needed".into());
            }
            args.push("--noconfirm".into());
            args.extend(packages.iter().cloned());
            plan.push(args);
        }
        "winget" => {
            for pkg in packages {
                let mut args = vec![
                    "install".into(),
                    "--id".into(),
                    pkg.clone(),
                    "--exact".into(),
                    "--source".into(),
                    "winget".into(),
                ];
                if let Some(ver) = pinned_version(pkg)
                    && valid_winget_version(&ver)
                {
                    args.push("--version".into());
                    args.push(ver);
                }
                args.extend([
                    "--accept-source-agreements".into(),
                    "--accept-package-agreements".into(),
                    "--disable-interactivity".into(),
                ]);
                plan.push(args);
            }
        }
        "choco" => {
            for pkg in packages {
                let mut args = vec!["install".into(), pkg.clone()];
                if let Some(ver) = pinned_version(pkg) {
                    args.push("--version".into());
                    args.push(ver);
                }
                args.push("-y".into());
                plan.push(args);
            }
        }
        "cargo" => {
            for pkg in packages {
                let mut args = vec!["install".into(), pkg.clone()];
                if let Some(ver) = pinned_version(pkg) {
                    args.push("--version".into());
                    args.push(ver);
                }
                plan.push(args);
            }
        }
        "npm" => {
            for pkg in packages {
                let target = match pinned_version(pkg) {
                    Some(ver) => format!("{pkg}@{ver}"),
                    None => pkg.clone(),
                };
                plan.push(vec!["install".into(), "--global".into(), target]);
            }
        }
        "pnpm" => {
            for pkg in packages {
                let target = match pinned_version(pkg) {
                    Some(ver) => format!("{pkg}@{ver}"),
                    None => pkg.clone(),
                };
                plan.push(vec!["add".into(), "--global".into(), target]);
            }
        }
        "pipx" => {
            for pkg in packages {
                let target = match pinned_version(pkg) {
                    Some(ver) => format!("{pkg}=={ver}"),
                    None => pkg.clone(),
                };
                plan.push(vec!["install".into(), target]);
            }
        }
        "uv" => {
            for pkg in packages {
                let target = match pinned_version(pkg) {
                    Some(ver) => format!("{pkg}=={ver}"),
                    None => pkg.clone(),
                };
                plan.push(vec!["tool".into(), "install".into(), target]);
            }
        }
        _ => return command_plan(manager, packages),
    }
    Ok(plan)
}

#[allow(dead_code)]
pub fn preview_package_install(
    manager: &str,
    packages: &[String],
) -> Result<Vec<CommandPreview>, String> {
    preview_package_install_with_specs(manager, packages, &[])
}

pub fn preview_package_install_with_specs(
    manager: &str,
    packages: &[String],
    specs: &[PackageInstallSpec],
) -> Result<Vec<CommandPreview>, String> {
    if packages.is_empty() || packages.len() > 100 {
        return Err("Select between 1 and 100 packages before previewing an install.".into());
    }
    for package in packages {
        if !valid_package_for_manager(manager, package) {
            return Err(format!("`{package}` is not a valid package name."));
        }
    }

    let previews = command_plan_with_specs(manager, packages, specs)?
        .into_iter()
        .map(|args| {
            let (executable, args) = executable_for(manager, &args);
            let display = std::iter::once(executable.clone())
                .chain(args.iter().cloned())
                .map(|part| quote_argument(&part))
                .collect::<Vec<_>>()
                .join(" ");
            CommandPreview {
                manager: manager.to_string(),
                executable,
                args,
                display,
            }
        })
        .collect::<Vec<_>>();
    Ok(previews)
}

async fn emit_line(
    app: &tauri::AppHandle,
    request: &InstallRequest,
    package: &str,
    state: &str,
    message: &str,
    completed: u32,
) {
    let payload = InstallProgress {
        job_id: request.job_id.clone(),
        package: package.to_string(),
        state: state.to_string(),
        message: message.to_string(),
        completed,
        total: request.packages.len() as u32,
    };
    let _ = app.emit("install-progress", payload);
}

async fn stream_output<R>(
    mut reader: R,
    app: tauri::AppHandle,
    request: InstallRequest,
    package: String,
    completed: u32,
    last_output: Arc<std::sync::Mutex<String>>,
) where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut chunk = [0u8; 4096];
    let mut buffer = Vec::<u8>::new();
    let mut last_cr_emit = Instant::now() - Duration::from_secs(1);

    while let Ok(read) = reader.read(&mut chunk).await {
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);

        while let Some(pos) = buffer.iter().position(|&b| b == b'\n' || b == b'\r') {
            let delimiter = buffer[pos];
            let segment: Vec<u8> = buffer.drain(..=pos).collect();
            let raw = String::from_utf8_lossy(&segment[..segment.len() - 1]);
            let message = raw.trim();
            if message.is_empty() {
                continue;
            }
            if let Ok(mut last) = last_output.lock() {
                *last = message.chars().take(500).collect();
            }
            // Throttle carriage-return progress updates (e.g. curl/pacman/winget bars)
            if delimiter == b'\r' && last_cr_emit.elapsed() < Duration::from_millis(250) {
                continue;
            }
            if delimiter == b'\r' {
                last_cr_emit = Instant::now();
            }
            emit_line(&app, &request, &package, "running", message, completed).await;
        }
        if buffer.len() > 8192 {
            buffer.clear();
        }
    }

    if !buffer.is_empty() {
        let raw = String::from_utf8_lossy(&buffer);
        let message = raw.trim();
        if !message.is_empty() {
            if let Ok(mut last) = last_output.lock() {
                *last = message.chars().take(500).collect();
            }
            emit_line(&app, &request, &package, "running", message, completed).await;
        }
    }
}

pub async fn install_packages(
    app: tauri::AppHandle,
    request: InstallRequest,
    cancel: Arc<AtomicBool>,
) -> Result<InstallSummary, String> {
    if request.packages.is_empty() {
        return Err("No packages were selected for installation.".into());
    }
    if request.packages.len() > 100
        || request
            .packages
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            != request.packages.len()
    {
        return Err("An install batch must contain at most 100 distinct package names.".into());
    }
    for package in &request.packages {
        if !valid_package_for_manager(&request.manager, package) {
            return Err(format!("`{package}` is not a valid package name."));
        }
    }

    #[cfg(windows)]
    if request.manager == "choco" && unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() } == 0
    {
        return Err("Chocolatey system installs require administrator privileges. Restart DistroMigrator as Administrator, review the command preview, then retry.".into());
    }

    #[cfg(unix)]
    if matches!(
        request.manager.as_str(),
        "apt" | "dnf" | "pacman" | "zypper" | "apk" | "xbps" | "emerge" | "slackware-local"
    ) && !running_as_root()
        && !command_exists("pkexec")
    {
        return Err("Installing system packages requires Polkit (pkexec) on this machine. Install or enable it, then retry.".into());
    }

    let plan =
        command_plan_with_specs(&request.manager, &request.packages, &request.package_specs)?;
    let plan_length = plan.len();
    let total = request.packages.len() as u32;
    let mut completed = 0;
    let mut last_message = String::new();
    let mut verified = Vec::<String>::new();

    emit_line(
        &app,
        &request,
        &request.packages.join(", "),
        "started",
        "Preparing the package manager…",
        0,
    )
    .await;

    for (command_index, args) in plan.into_iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            return Ok(failed_summary(
                &request,
                "Installation cancelled.",
                None,
                &verified,
            ));
        }
        let (executable, args) = executable_for(&request.manager, &args);
        let Some(path) = resolve_executable(&executable) else {
            let message = format!("`{executable}` is not installed or is not on PATH.");
            emit_line(
                &app,
                &request,
                &request.packages[0],
                "failed",
                &message,
                completed,
            )
            .await;
            return Ok(failed_summary(&request, &message, None, &verified));
        };
        if matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("cmd" | "bat")
        ) {
            return Ok(failed_summary(
                &request,
                "Package manager resolves to a Windows batch shim; execution is blocked to protect package arguments.",
                None,
                &verified,
            ));
        }

        let mut command = crate::process::command(path);
        command
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                let message = format!("Could not start `{executable}`: {error}");
                emit_line(
                    &app,
                    &request,
                    &request.packages[0],
                    "failed",
                    &message,
                    completed,
                )
                .await;
                return Ok(failed_summary(&request, &message, None, &verified));
            }
        };

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let last_output = Arc::new(std::sync::Mutex::new(String::new()));
        let package_label = if plan_length == 1 {
            if request.packages.len() == 1 {
                request.packages[0].clone()
            } else {
                format!("{} packages", request.packages.len())
            }
        } else {
            request
                .packages
                .get(command_index)
                .cloned()
                .unwrap_or_else(|| format!("Package {}", command_index + 1))
        };

        let stdout_task = stdout.map(|reader| {
            stream_output(
                reader,
                app.clone(),
                request.clone(),
                package_label.clone(),
                completed,
                last_output.clone(),
            )
        });
        let stderr_task = stderr.map(|reader| {
            stream_output(
                reader,
                app.clone(),
                request.clone(),
                package_label.clone(),
                completed,
                last_output.clone(),
            )
        });

        if let Some(task) = stdout_task {
            tokio::spawn(task);
        }
        if let Some(task) = stderr_task {
            tokio::spawn(task);
        }

        let timeout_minutes = if request.manager == "emerge" { 240 } else { 30 };
        let started = Instant::now();
        let status = loop {
            if cancel.load(Ordering::SeqCst) {
                let _ = child.kill().await;
                let names = if plan_length == 1 {
                    &request.packages[..]
                } else {
                    &request.packages[command_index..command_index + 1]
                };
                for name in names {
                    if !verified.contains(name) && verify_installed(&request.manager, name).await {
                        verified.push(name.clone());
                    }
                }
                emit_line(
                    &app,
                    &request,
                    &package_label,
                    "failed",
                    "Installation cancelled.",
                    completed,
                )
                .await;
                return Ok(failed_summary(
                    &request,
                    "Installation cancelled.",
                    None,
                    &verified,
                ));
            }
            match tokio::time::timeout(Duration::from_millis(200), child.wait()).await {
                Ok(Ok(status)) => break status,
                Ok(Err(error)) => {
                    return Ok(failed_summary(
                        &request,
                        &format!("Package manager wait failed: {error}"),
                        None,
                        &verified,
                    ));
                }
                Err(_) => {}
            }
            if started.elapsed() >= Duration::from_secs(60 * timeout_minutes) {
                let _ = child.kill().await;
                let names = if plan_length == 1 {
                    &request.packages[..]
                } else {
                    &request.packages[command_index..command_index + 1]
                };
                for name in names {
                    if !verified.contains(name) && verify_installed(&request.manager, name).await {
                        verified.push(name.clone());
                    }
                }
                return Ok(failed_summary(
                    &request,
                    &format!("Installation timed out after {timeout_minutes} minutes."),
                    None,
                    &verified,
                ));
            }
        };

        if status.success() {
            let verify_names = if plan_length == 1 {
                &request.packages[..]
            } else {
                &request.packages[command_index..command_index + 1]
            };
            for name in verify_names {
                if !verify_installed(&request.manager, name).await {
                    let message = format!(
                        "`{name}` could not be verified as installed after the package manager exited successfully."
                    );
                    emit_line(&app, &request, name, "failed", &message, completed).await;
                    return Ok(failed_summary(&request, &message, status.code(), &verified));
                }
                verified.push(name.clone());
            }
            completed = if plan_length == 1 {
                total
            } else {
                (completed + 1).min(total)
            };
            last_message = "Installation completed successfully.".into();
            emit_line(
                &app,
                &request,
                &package_label,
                "succeeded",
                &last_message,
                completed,
            )
            .await;
        } else {
            let code = status.code();
            let names = if plan_length == 1 {
                &request.packages[..]
            } else {
                &request.packages[command_index..command_index + 1]
            };
            let mut all_verified = !names.is_empty();
            for name in names {
                if verified.contains(name) || verify_installed(&request.manager, name).await {
                    if !verified.contains(name) {
                        verified.push(name.clone());
                    }
                } else {
                    all_verified = false;
                }
            }
            // WinGet returns non-zero (e.g. 0x8A15002B / -1978335189) when the package is already
            // installed with no newer upgrade available. If verification confirms it is installed,
            // treat this step as succeeded rather than failing the restore.
            if request.manager == "winget" && all_verified {
                completed = if plan_length == 1 {
                    total
                } else {
                    (completed + 1).min(total)
                };
                last_message = "Already installed and verified via WinGet.".into();
                emit_line(
                    &app,
                    &request,
                    &package_label,
                    "succeeded",
                    &last_message,
                    completed,
                )
                .await;
                continue;
            }
            last_message = match code {
                Some(code) => format!("The package manager exited with code {code}."),
                None => "The package manager was stopped before it could finish.".into(),
            };
            if let Ok(output) = last_output.lock()
                && !output.is_empty()
            {
                last_message.push_str(&format!(" Last output: {output}"));
            }
            emit_line(
                &app,
                &request,
                &package_label,
                "failed",
                &last_message,
                completed,
            )
            .await;
            return Ok(failed_summary(&request, &last_message, code, &verified));
        }
    }

    if cancel.load(Ordering::SeqCst) {
        return Ok(failed_summary(
            &request,
            "Installation cancelled.",
            None,
            &verified,
        ));
    }
    Ok(InstallSummary {
        job_id: request.job_id,
        manager: request.manager,
        packages: request.packages,
        succeeded: true,
        exit_code: Some(0),
        message: last_message,
        verified_packages: verified,
        status: "succeeded".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::{command_plan, valid_package_for_manager, valid_package_name};

    #[test]
    fn install_plans_cover_supported_native_managers() {
        let packages = vec!["Git.Git".to_string()];
        for manager in [
            "apt", "dnf", "pacman", "zypper", "apk", "xbps", "emerge", "nix", "winget", "choco",
        ] {
            let plan = command_plan(manager, &packages).unwrap();
            assert!(!plan.is_empty(), "{manager}");
            let expected = if manager == "nix" {
                "nixpkgs#Git.Git"
            } else {
                "Git.Git"
            };
            assert!(
                plan.iter().flatten().any(|argument| argument == expected),
                "{manager} plan should include {expected}"
            );
        }
    }

    #[test]
    fn unsafe_package_arguments_are_rejected() {
        for name in ["", "--config", "git;rm", "name with space", "a\nnew"] {
            assert!(!valid_package_name(name), "{name:?}");
        }
        assert!(valid_package_name("Git.Git"));
        assert!(valid_package_name("org.mozilla.firefox"));
        assert!(!valid_package_for_manager("emerge", "@world"));
        assert!(!valid_package_for_manager("emerge", "git"));
        assert!(valid_package_for_manager("emerge", "app-vcs/git"));
        assert!(!valid_package_for_manager("apt", "@world"));
        assert!(!valid_package_for_manager("nix", "github:other/repo"));
        assert!(!valid_package_for_manager("scoop", "git;calc"));
        assert!(command_plan("scoop", &["git".into()]).is_ok());
    }

    #[tokio::test]
    async fn only_one_installation_can_run_and_cancel_is_scoped() {
        let coordinator = super::InstallCoordinator::default();
        let flag = coordinator.begin("first").await.unwrap();
        assert!(coordinator.begin("second").await.is_err());
        assert!(coordinator.cancel("second").await.is_err());
        coordinator.cancel("first").await.unwrap();
        assert!(flag.load(std::sync::atomic::Ordering::SeqCst));
        coordinator.finish("first").await;
        assert!(coordinator.begin("second").await.is_ok());
    }

    #[test]
    fn failed_summary_reports_partial_and_cancelled_states() {
        let request = crate::models::InstallRequest {
            job_id: "test".into(),
            manager: "apt".into(),
            packages: vec!["git".into(), "curl".into()],
            package_specs: vec![],
        };
        let partial = super::failed_summary(
            &request,
            "Package manager exited with code 1",
            Some(1),
            &["git".into()],
        );
        assert_eq!(partial.status, "partial");
        assert_eq!(partial.verified_packages, ["git"]);
        assert!(!partial.succeeded);
        let cancelled = super::failed_summary(&request, "Installation cancelled.", None, &[]);
        assert_eq!(cancelled.status, "cancelled");
    }

    #[test]
    fn winget_rejects_linux_distro_version_strings() {
        assert!(!super::valid_winget_version("7:8.0.1-3ubuntu2"));
        assert!(!super::valid_winget_version("4.2.3-2ubuntu2"));
        assert!(!super::valid_winget_version(
            "22.22.1+dfsg+~cs22.19.15-1ubuntu1"
        ));
        assert!(super::valid_winget_version("4.2.3"));
        assert!(super::valid_winget_version("22.22.1"));

        let specs = vec![crate::models::PackageInstallSpec {
            name: "Kitware.CMake".into(),
            version: Some("4.2.3-2ubuntu2".into()),
            use_latest: false,
        }];
        let plan =
            super::command_plan_with_specs("winget", &["Kitware.CMake".into()], &specs).unwrap();
        assert!(!plan[0].iter().any(|arg| arg == "--version"));
    }
}
