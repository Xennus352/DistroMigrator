//! Background commands must never create a Windows console window.
use std::ffi::OsStr;

pub fn command(program: impl AsRef<OsStr>) -> tokio::process::Command {
    let mut command = tokio::process::Command::new(program);
    #[cfg(windows)]
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    command
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true);
    command
}

#[cfg(all(test, windows))]
mod tests {
    #[tokio::test]
    async fn windows_background_process_has_no_console_window() {
        let script = r#"Add-Type -Name NativeConsole -Namespace DM -MemberDefinition '[System.Runtime.InteropServices.DllImport("kernel32.dll")] public static extern System.IntPtr GetConsoleWindow();'; if ([DM.NativeConsole]::GetConsoleWindow() -ne [IntPtr]::Zero) { exit 1 }; Write-Output 'background-ok'"#;
        let output = super::command("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output()
            .await
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("background-ok"));
    }
}
