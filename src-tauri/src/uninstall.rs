//! Launch the installer-owned Windows uninstaller; never delete app files ourselves.
#[cfg(any(windows, test))]
use std::path::{Path, PathBuf};

#[cfg(any(windows, test))]
#[derive(Debug, PartialEq)]
enum UninstallPlan {
    Nsis(PathBuf),
    Msi(String),
}

#[cfg(any(windows, test))]
fn valid_product_code(code: &str) -> bool {
    code.len() == 38
        && code.bytes().enumerate().all(|(index, byte)| match index {
            0 => byte == b'{',
            37 => byte == b'}',
            9 | 14 | 19 | 24 => byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        })
}

#[cfg(any(windows, test))]
fn normalized_windows_path(path: &str) -> String {
    path.trim()
        .trim_matches('"')
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

#[cfg(any(windows, test))]
fn find_plan(directory: &Path, registry: &str) -> Result<UninstallPlan, String> {
    let nsis = directory.join("uninstall.exe");
    if nsis.is_file() {
        return Ok(UninstallPlan::Nsis(nsis));
    }
    #[derive(serde::Deserialize)]
    struct Registration {
        code: String,
        location: String,
    }
    let entries: Vec<Registration> = serde_json::from_str(registry.trim_start_matches('\u{feff}'))
        .map_err(|error| format!("Could not read Windows uninstall registration: {error}"))?;
    let location = normalized_windows_path(&directory.to_string_lossy());
    let codes = entries
        .iter()
        .filter(|entry| {
            valid_product_code(&entry.code) && normalized_windows_path(&entry.location) == location
        })
        .map(|entry| entry.code.clone())
        .collect::<std::collections::BTreeSet<_>>();
    if codes.len() == 1 {
        return Ok(UninstallPlan::Msi(codes.into_iter().next().unwrap()));
    }
    Err("The uninstaller for this copy of DistroMigrator could not be identified. Reinstall DistroMigrator into this same folder to repair its uninstall files, then try again. You can also check Windows Settings > Apps > Installed apps.".into())
}

#[cfg(windows)]
async fn installed_plan() -> Result<UninstallPlan, String> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let directory = executable
        .parent()
        .ok_or("The application folder could not be found.")?;
    if directory.join("uninstall.exe").is_file() {
        return find_plan(directory, "[]");
    }
    // MSI writes ARPINSTALLLOCATION. Match that exact folder, not just a product
    // name, so another installed copy cannot be removed accidentally. Never run
    // an arbitrary UninstallString from the registry through a shell.
    let script = r#"$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[System.Text.UTF8Encoding]::new(); $paths=@('HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*'); $entries=@(Get-ItemProperty -Path $paths -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -eq 'DistroMigrator' -and $_.WindowsInstaller -eq 1 } | ForEach-Object { @{code=[string]$_.PSChildName;location=[string]$_.InstallLocation} }); ConvertTo-Json -InputObject $entries -Compress"#;
    let powershell = crate::system::resolve_executable("powershell")
        .ok_or("Windows PowerShell is needed to find the MSI uninstall registration.")?;
    let output = tokio::time::timeout(
        std::time::Duration::from_secs(15),
        crate::process::command(powershell)
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output(),
    )
    .await
    .map_err(|_| "Finding the Windows uninstaller timed out. Please try again.")?
    .map_err(|error| format!("Could not find the Windows uninstaller: {error}"))?;
    if !output.status.success() {
        return Err("Windows could not read the uninstall registration. Try Windows Settings > Apps > Installed apps, or repair the installation.".into());
    }
    find_plan(directory, &String::from_utf8_lossy(&output.stdout))
}

#[cfg(windows)]
fn launch_uninstaller(plan: UninstallPlan) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;

    let (program, arguments) = match plan {
        UninstallPlan::Nsis(path) => (path, String::new()),
        UninstallPlan::Msi(code) => {
            let root =
                std::env::var_os("SystemRoot").ok_or("Windows system folder was not found.")?;
            (
                PathBuf::from(root).join("System32/msiexec.exe"),
                format!("/x {code}"),
            )
        }
    };
    let wide = |value: &OsStr| value.encode_wide().chain(Some(0)).collect::<Vec<_>>();
    let operation = wide(OsStr::new("open"));
    let program = wide(program.as_os_str());
    let arguments = wide(OsStr::new(&arguments));
    // ShellExecute honours installer elevation manifests and keeps the
    // uninstaller alive after this app exits, without opening a console.
    // All pointers refer to NUL-terminated buffers alive throughout the call.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            program.as_ptr(),
            arguments.as_ptr(),
            std::ptr::null(),
            1,
        )
    } as isize;
    if result <= 32 {
        return Err(format!(
            "Windows could not open the uninstaller (error {result}). If administrator approval was cancelled, try again. Otherwise reinstall DistroMigrator in the same folder to repair the uninstaller."
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn uninstall_application(app: tauri::AppHandle) -> Result<bool, String> {
    #[cfg(not(windows))]
    {
        let _ = app;
        Err("Use your operating system's package manager to uninstall DistroMigrator on this platform.".into())
    }
    #[cfg(windows)]
    {
        use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

        if cfg!(debug_assertions) {
            return Err(
                "Uninstall is available in an installed release copy of DistroMigrator.".into(),
            );
        }
        let plan = installed_plan().await?;
        let prompt_app = app.clone();
        let confirmed = tokio::task::spawn_blocking(move || {
            prompt_app.dialog()
                .message("DistroMigrator will close and open the Windows uninstaller. Finish any running installations first. Exported Markdown backups and migrated applications will stay on your computer. Continue?")
                .title("Uninstall DistroMigrator?")
                .kind(MessageDialogKind::Warning)
                .buttons(MessageDialogButtons::OkCancelCustom("Uninstall".into(), "Cancel".into()))
                .blocking_show()
        }).await.map_err(|error| format!("Could not show uninstall confirmation: {error}"))?;
        if !confirmed {
            return Ok(false);
        }

        let (sender, receiver) = futures::channel::oneshot::channel();
        app.run_on_main_thread(move || {
            let _ = sender.send(launch_uninstaller(plan));
        })
        .map_err(|error| format!("Could not open the Windows uninstaller: {error}"))?;
        receiver
            .await
            .map_err(|_| "The uninstall launch was interrupted. Please try again.")??;
        app.exit(0);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CODE: &str = "{12345678-1234-1234-1234-123456789ABC}";

    #[test]
    fn msi_uninstall_requires_exact_install_location_and_product_code() {
        let entries = serde_json::json!([
            {"code": CODE, "location": r#""C:\Apps\DistroMigrator\""#},
            {"code": "{99999999-1234-1234-1234-123456789ABC}", "location": r"C:\Other copy"}
        ]);
        assert_eq!(
            find_plan(Path::new("c:/apps/distromigrator"), &entries.to_string()).unwrap(),
            UninstallPlan::Msi(CODE.into())
        );
        assert!(find_plan(Path::new("c:/different"), &entries.to_string()).is_err());
        assert!(find_plan(Path::new("c:/apps/distromigrator"), "[]").is_err());
    }

    #[test]
    fn malformed_and_ambiguous_registration_cannot_launch_an_uninstaller() {
        for code in [
            "",
            "msiexec /x anything",
            "{12345678-1234-1234-1234-123456789ABZ}",
        ] {
            assert!(!valid_product_code(code));
        }
        let entries = serde_json::json!([
            {"code": CODE, "location": r"C:\Apps\DM"},
            {"code": "{99999999-1234-1234-1234-123456789ABC}", "location": r"C:\Apps\DM"}
        ]);
        assert!(find_plan(Path::new("C:/Apps/DM"), &entries.to_string()).is_err());
        assert!(find_plan(Path::new("C:/Apps/DM"), "not JSON").is_err());
    }

    #[test]
    fn nsis_uninstaller_is_resolved_beside_the_app_without_registry_access() {
        let directory =
            std::env::temp_dir().join(format!("dm-uninstall-test-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("uninstall.exe");
        std::fs::write(&path, b"test fixture, never executed").unwrap();
        assert_eq!(
            find_plan(&directory, "invalid registry").unwrap(),
            UninstallPlan::Nsis(path.clone())
        );
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }
}
