mod config_restore;
mod history;
mod installer;
mod integrity;
mod markdown;
mod models;
mod packages;
mod process;
mod requirements;
mod restore;
mod support;
mod system;
mod uninstall;
mod updates;

use installer::{InstallCoordinator, install_packages, preview_package_install_with_specs};
use markdown::{build_backup_markdown, parse_backup_markdown, read_backup_file, write_backup_file};
use models::{
    AppBuildInfo, BackupDocument, CommandPreview, InstallRequest, InstallSummary,
    PackageInstallSpec, RestorePreview, ScanResult, SystemDetails, SystemInfo,
};
use requirements::{
    RequirementInfo, RequirementInstallResult, check_requirements, install_requirement,
};
use restore::prepare_restore;
use system::{detect_system, get_system_details};
use updates::{UpdateSession, check_for_update, download_update, restart_to_update};

#[cfg(target_os = "macos")]
#[tauri::command]
fn set_glass_theme(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    dark: bool,
) -> Result<(), String> {
    use tauri_plugin_liquid_glass::{GlassMaterialVariant, LiquidGlassConfig, LiquidGlassExt};
    app.liquid_glass()
        .set_effect(
            &window,
            LiquidGlassConfig {
                corner_radius: 24.0,
                tint_color: Some(if dark { "#13252a28" } else { "#eaf8f220" }.into()),
                variant: GlassMaterialVariant::Sidebar,
                ..Default::default()
            },
        )
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "macos"))]
#[tauri::command]
fn set_glass_theme(_dark: bool) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
async fn detect_system_command() -> Result<SystemInfo, String> {
    Ok(detect_system().await)
}

#[tauri::command]
async fn scan_system(paths: Vec<String>) -> Result<ScanResult, String> {
    let system = detect_system().await;
    let (packages, mut warnings) = packages::scan_packages(&system).await;
    let package_names = packages
        .iter()
        .map(|package| package.name.clone())
        .collect::<Vec<_>>();
    let tool_ids = system
        .tools
        .iter()
        .map(|tool| tool.id.clone())
        .collect::<Vec<_>>();
    let mut config_paths = packages::discover_config_paths(&package_names, &tool_ids);
    config_paths.extend(paths);
    config_paths.sort();
    config_paths.dedup();
    let (dotfiles, dotfile_warnings) =
        tokio::task::spawn_blocking(move || packages::scan_dotfiles(&config_paths))
            .await
            .map_err(|error| format!("The configuration scan was interrupted: {error}"))?;

    warnings.extend(dotfile_warnings);
    if packages.is_empty() {
        warnings.push(
            "No explicitly installed packages were reported by the active package manager.".into(),
        );
    }

    Ok(ScanResult {
        system,
        packages,
        dotfiles,
        warnings,
    })
}

#[tauri::command]
fn create_backup_markdown(scan: ScanResult) -> Result<String, String> {
    Ok(build_backup_markdown(&scan))
}

#[tauri::command]
fn save_backup_file(path: String, markdown: String) -> Result<String, String> {
    write_backup_file(&path, &markdown)
}

#[tauri::command]
fn read_backup_file_command(path: String) -> Result<String, String> {
    read_backup_file(&path)
}

#[tauri::command]
fn list_backup_history(app: tauri::AppHandle) -> Result<Vec<history::BackupHistoryEntry>, String> {
    history::list(&app)
}

#[tauri::command]
fn record_backup_history(
    app: tauri::AppHandle,
    entry: history::BackupHistoryEntry,
) -> Result<Vec<history::BackupHistoryEntry>, String> {
    history::record(&app, entry)
}

#[tauri::command]
fn verify_backup_history(path: String) -> Result<history::BackupVerification, String> {
    history::verify(&path)
}

#[tauri::command]
fn save_activity_log(path: String, content: String) -> Result<String, String> {
    history::write_activity_log(&path, &content)
}

#[tauri::command]
fn parse_backup_document(content: String) -> Result<BackupDocument, String> {
    parse_backup_markdown(&content)
}

#[tauri::command]
async fn extract_configuration(
    document: BackupDocument,
    destination: String,
) -> Result<String, String> {
    tokio::task::spawn_blocking(move || config_restore::extract_to_staging(&document, &destination))
        .await
        .map_err(|error| format!("Extraction stopped: {error}"))?
}

#[tauri::command]
async fn prepare_restore_preview(
    document: BackupDocument,
    target_system: SystemInfo,
    allow_online_lookup: Option<bool>,
) -> Result<RestorePreview, String> {
    let mut preview = prepare_restore(&document, &target_system);
    let host = detect_system().await;
    let (packages, warnings) = packages::scan_installed_packages(&host).await;
    restore::mark_installed(&mut preview, &packages, warnings);
    restore::verify_and_enrich_restore(&mut preview, &host, allow_online_lookup.unwrap_or(false))
        .await;
    Ok(preview)
}

#[tauri::command]
fn preview_package_command(
    manager: String,
    packages: Vec<String>,
    package_specs: Option<Vec<PackageInstallSpec>>,
) -> Result<Vec<CommandPreview>, String> {
    let specs = package_specs.unwrap_or_default();
    preview_package_install_with_specs(&manager, &packages, &specs)
}

#[tauri::command]
fn get_app_build_info() -> AppBuildInfo {
    let version = env!("CARGO_PKG_VERSION").to_string();
    let target_os = std::env::consts::OS.to_string();
    let target_arch = std::env::consts::ARCH.to_string();
    let build_profile = if cfg!(debug_assertions) {
        "development".to_string()
    } else {
        "production".to_string()
    };

    let (package_format, uninstall_supported, uninstall_hint) = {
        #[cfg(windows)]
        {
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(std::path::Path::to_path_buf));
            let is_nsis = exe_dir
                .as_ref()
                .is_some_and(|dir| dir.join("uninstall.exe").is_file());
            let fmt = if is_nsis {
                "Windows NSIS (.exe)".to_string()
            } else if cfg!(debug_assertions) {
                "Windows dev build".to_string()
            } else {
                "Windows MSI (.msi)".to_string()
            };
            (
                fmt,
                !cfg!(debug_assertions),
                "Launches the official Windows uninstaller while keeping your exported backups."
                    .to_string(),
            )
        }
        #[cfg(target_os = "macos")]
        {
            (
                "macOS App Bundle (.dmg / .app)".to_string(),
                false,
                "Move DistroMigrator.app from /Applications to Trash to uninstall. Your backups stay intact.".to_string(),
            )
        }
        #[cfg(target_os = "linux")]
        {
            let fmt = if std::env::var_os("APPIMAGE").is_some() {
                "Linux AppImage".to_string()
            } else if std::path::Path::new("/var/lib/dpkg/info/distromigrator.list").exists() {
                "Debian / Ubuntu (.deb)".to_string()
            } else if std::path::Path::new("/usr/bin/distromigrator").exists() {
                "Linux System Package (.rpm / .pkg)".to_string()
            } else if cfg!(debug_assertions) {
                "Linux dev build".to_string()
            } else {
                "Linux Portable Binary".to_string()
            };
            let hint = if std::env::var_os("APPIMAGE").is_some() {
                "Delete the DistroMigrator .AppImage file to uninstall. Your exported backups stay untouched.".to_string()
            } else if std::path::Path::new("/var/lib/dpkg/info/distromigrator.list").exists() {
                "Run `sudo apt remove distromigrator` to uninstall cleanly while keeping your backups.".to_string()
            } else {
                "Remove DistroMigrator using your Linux package manager (e.g. apt, dnf, or pacman)."
                    .to_string()
            };
            (fmt, false, hint)
        }
    };

    AppBuildInfo {
        version,
        package_format,
        target_os,
        target_arch,
        build_profile,
        uninstall_supported,
        uninstall_hint,
    }
}

#[tauri::command]
async fn install_package_batch(
    app: tauri::AppHandle,
    coordinator: tauri::State<'_, InstallCoordinator>,
    request: InstallRequest,
) -> Result<InstallSummary, String> {
    let cancel = coordinator.begin(&request.job_id).await?;
    let result = install_packages(app, request.clone(), cancel).await;
    coordinator.finish(&request.job_id).await;
    result
}

#[tauri::command]
async fn cancel_installation(
    coordinator: tauri::State<'_, InstallCoordinator>,
    job_id: String,
) -> Result<(), String> {
    coordinator.cancel(&job_id).await
}

#[tauri::command]
async fn get_system_details_command() -> Result<SystemDetails, String> {
    Ok(get_system_details().await)
}

#[tauri::command]
async fn check_requirements_command() -> Result<Vec<RequirementInfo>, String> {
    Ok(check_requirements().await)
}

#[tauri::command]
async fn install_requirement_command(
    coordinator: tauri::State<'_, InstallCoordinator>,
    id: String,
) -> Result<RequirementInstallResult, String> {
    let job_id = format!("requirement:{id}");
    coordinator.begin(&job_id).await?;
    let result = install_requirement(&id).await;
    coordinator.finish(&job_id).await;
    result
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.plugin(tauri_plugin_liquid_glass::init());
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(UpdateSession::default())
        .manage(InstallCoordinator::default())
        .invoke_handler(tauri::generate_handler![
            detect_system_command,
            scan_system,
            create_backup_markdown,
            save_backup_file,
            read_backup_file_command,
            list_backup_history,
            record_backup_history,
            verify_backup_history,
            save_activity_log,
            parse_backup_document,
            extract_configuration,
            prepare_restore_preview,
            preview_package_command,
            install_package_batch,
            cancel_installation,
            get_system_details_command,
            check_requirements_command,
            install_requirement_command,
            set_glass_theme,
            check_for_update,
            download_update,
            restart_to_update,
            support::open_support_page,
            uninstall::uninstall_application,
            get_app_build_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running DistroMigrator");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn live_scan_exports_an_importable_backup() {
        let scan = scan_system(Vec::new()).await.unwrap();
        assert!(!scan.system.os.is_empty());
        #[cfg(target_os = "linux")]
        if scan.system.package_managers.iter().any(|manager| {
            manager.available
                && matches!(
                    manager.id.as_str(),
                    "apt" | "pacman" | "dnf" | "zypper" | "apk" | "xbps" | "emerge"
                )
        }) {
            assert!(
                !scan.packages.is_empty(),
                "A supported host manager returned no packages: {:?}",
                scan.warnings
            );
        }
        let markdown = build_backup_markdown(&scan);
        let imported = parse_backup_markdown(&markdown).unwrap();
        let package_count: usize = imported
            .package_groups
            .iter()
            .map(|group| group.packages.len())
            .sum();
        assert_eq!(package_count, scan.packages.len());
        assert_eq!(imported.dotfiles.len(), scan.dotfiles.len());
    }
}
