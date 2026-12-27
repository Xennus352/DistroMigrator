# Updated DistroMigrator installers — 2026-12-02

Built Windows x64 setup EXE and Linux x64 DEB/RPM from the current source, including the Windows Settings uninstall action, hidden background commands, scan fallback, notification changes, and DM icons.

The TypeScript production build and 19 Rust tests passed during validation. Windows was compiled with the MSVC target and packaged with NSIS. Static checks verified the Windows GUI subsystem, the uninstall confirmation text, DM icon resources matching the project ICO, and system-only runtime imports (no separate WebView2Loader.dll or Visual C++ runtime DLL dependency). The installer includes WebView2 bootstrap provisioning. Linux package archives were checked.

These are unsigned local installers, not published updates. The app version remains 0.1.0. Windows installation, startup, scanning and uninstallation still need testing on Windows 10/11. Cross-OS migration remains limited to mapped applications available on the target OS; configurations are applied manually.

SHA-256 checksums accompany the artifacts. Do not use older signature files with these installers.
