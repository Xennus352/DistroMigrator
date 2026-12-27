use std::{process::Stdio, time::Duration};

use tauri::Emitter;
use tokio::io::{AsyncBufReadExt, BufReader};

#[cfg(unix)]
use crate::system::command_exists;
use crate::{
    models::{CommandPreview, InstallProgress, InstallRequest, InstallSummary},
    system::resolve_executable,
};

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
        }),
        "apt" | "dnf" | "zypper" | "apk" | "pacman" | "yay" | "paru" | "xbps" | "winget"
        | "choco" => !name.contains(['@', '/']),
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
                    "flathub".into(),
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

fn executable_for(manager: &str, args: &[String]) -> (String, Vec<String>) {
    let executable = match manager {
        "apt" => "apt-get".to_string(),
        "xbps" => "xbps-install".to_string(),
        _ => manager.to_string(),
    };
    let mut args = args.to_vec();

    #[cfg(unix)]
    if matches!(
        manager,
        "apt" | "dnf" | "pacman" | "zypper" | "apk" | "xbps" | "emerge"
    ) && !running_as_root()
        && command_exists("pkexec")
    {
        args.insert(0, executable.clone());
        return ("pkexec".into(), args);
    }

    let _ = &mut args;
    (executable, args)
}

pub fn preview_package_install(
    manager: &str,
    packages: &[String],
) -> Result<Vec<CommandPreview>, String> {
    if packages.is_empty() {
        return Err("Select at least one package before previewing an install.".into());
    }
    for package in packages {
        if !valid_package_for_manager(manager, package) {
            return Err(format!("`{package}` is not a valid package name."));
        }
    }

    let previews = command_plan(manager, packages)?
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
    reader: R,
    app: tauri::AppHandle,
    request: InstallRequest,
    package: String,
    completed: u32,
) where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut lines = BufReader::new(reader).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let message = line.trim();
        if !message.is_empty() {
            emit_line(&app, &request, &package, "running", message, completed).await;
        }
    }
}

pub async fn install_packages(
    app: tauri::AppHandle,
    request: InstallRequest,
) -> Result<InstallSummary, String> {
    if request.packages.is_empty() {
        return Err("No packages were selected for installation.".into());
    }
    for package in &request.packages {
        if !valid_package_for_manager(&request.manager, package) {
            return Err(format!("`{package}` is not a valid package name."));
        }
    }

    #[cfg(unix)]
    if matches!(
        request.manager.as_str(),
        "apt" | "dnf" | "pacman" | "zypper" | "apk" | "xbps" | "emerge"
    ) && !running_as_root()
        && !command_exists("pkexec")
    {
        return Err("Installing system packages requires Polkit (pkexec) on this machine. Install or enable it, then retry.".into());
    }

    let plan = command_plan(&request.manager, &request.packages)?;
    let plan_length = plan.len();
    let total = request.packages.len() as u32;
    let mut completed = 0;
    let mut last_message = String::new();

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
            return Ok(InstallSummary {
                job_id: request.job_id,
                manager: request.manager,
                packages: request.packages,
                succeeded: false,
                exit_code: None,
                message,
            });
        };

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
                return Ok(InstallSummary {
                    job_id: request.job_id,
                    manager: request.manager,
                    packages: request.packages,
                    succeeded: false,
                    exit_code: None,
                    message,
                });
            }
        };

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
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
            )
        });
        let stderr_task = stderr.map(|reader| {
            stream_output(
                reader,
                app.clone(),
                request.clone(),
                package_label.clone(),
                completed,
            )
        });

        if let Some(task) = stdout_task {
            tokio::spawn(task);
        }
        if let Some(task) = stderr_task {
            tokio::spawn(task);
        }

        let timeout_minutes = if request.manager == "emerge" { 240 } else { 30 };
        let status = tokio::time::timeout(Duration::from_secs(60 * timeout_minutes), child.wait())
            .await
            .map_err(|_| format!("The installation timed out after {timeout_minutes} minutes."))?
            .map_err(|error| format!("The package manager stopped unexpectedly: {error}"))?;

        if status.success() {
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
            last_message = match code {
                Some(code) => format!("The package manager exited with code {code}."),
                None => "The package manager was stopped before it could finish.".into(),
            };
            emit_line(
                &app,
                &request,
                &package_label,
                "failed",
                &last_message,
                completed,
            )
            .await;
            return Ok(InstallSummary {
                job_id: request.job_id,
                manager: request.manager,
                packages: request.packages,
                succeeded: false,
                exit_code: code,
                message: last_message,
            });
        }
    }

    Ok(InstallSummary {
        job_id: request.job_id,
        manager: request.manager,
        packages: request.packages,
        succeeded: true,
        exit_code: Some(0),
        message: last_message,
    })
}

#[cfg(test)]
mod tests {
    use super::{command_plan, valid_package_for_manager, valid_package_name};

    #[test]
    fn install_plans_cover_supported_native_managers() {
        let packages = vec!["Git.Git".to_string()];
        for manager in [
            "apt", "dnf", "pacman", "zypper", "apk", "xbps", "emerge", "winget", "scoop", "choco",
        ] {
            let plan = command_plan(manager, &packages).unwrap();
            assert!(!plan.is_empty(), "{manager}");
            assert!(plan.iter().flatten().any(|argument| argument == "Git.Git"));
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
    }
}
