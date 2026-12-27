mod installer;
mod markdown;
mod models;
mod packages;
mod process;
mod requirements;
mod restore;
mod system;
mod uninstall;
mod updates;

use installer::{install_packages, preview_package_install};
use markdown::{build_backup_markdown, parse_backup_markdown, read_backup_file, write_backup_file};
use models::{
    BackupDocument, CommandPreview, InstallRequest, InstallSummary, RestorePreview, ScanResult,
    SystemDetails, SystemInfo,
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
fn parse_backup_document(content: String) -> Result<BackupDocument, String> {
    parse_backup_markdown(&content)
}

#[tauri::command]
fn prepare_restore_preview(
    document: BackupDocument,
    target_system: SystemInfo,
) -> Result<RestorePreview, String> {
    Ok(prepare_restore(&document, &target_system))
}

#[tauri::command]
fn preview_package_command(
    manager: String,
    packages: Vec<String>,
) -> Result<Vec<CommandPreview>, String> {
    preview_package_install(&manager, &packages)
}

#[tauri::command]
async fn install_package_batch(
    app: tauri::AppHandle,
    request: InstallRequest,
) -> Result<InstallSummary, String> {
    install_packages(app, request).await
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
async fn install_requirement_command(id: String) -> Result<RequirementInstallResult, String> {
    install_requirement(&id).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.plugin(tauri_plugin_liquid_glass::init());
    builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(UpdateSession::default())
        .invoke_handler(tauri::generate_handler![
            detect_system_command,
            scan_system,
            create_backup_markdown,
            save_backup_file,
            read_backup_file_command,
            parse_backup_document,
            prepare_restore_preview,
            preview_package_command,
            install_package_batch,
            get_system_details_command,
            check_requirements_command,
            install_requirement_command,
            set_glass_theme,
            check_for_update,
            download_update,
            restart_to_update,
            uninstall::uninstall_application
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
