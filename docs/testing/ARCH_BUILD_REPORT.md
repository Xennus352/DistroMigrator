# Arch Linux build report

Date: 2026-12-27

## Result

**PARTIAL.** Current-source Rust tests/Clippy, frontend checks, a Linux Tauri build, and DEB/RPM bundle generation passed. The built application could not initialize GTK because Codex sandbox policy denies Unix socket connections. AppImage generation is blocked by DNS while fetching AppRun. No package was installed and no Docker command was run.

## Environment

Arch Linux x86_64; user-verified Hyprland 0.57.2 + Wayland; Node 24.22.1; pnpm 12.8.1; Rust/Cargo 1.100.1; GTK 3.24.52; WebKitGTK 4.1 2.54.4.

## Executed commands

- `pnpm exec tsc --noEmit` — **PASS**, no diagnostics.
- `pnpm build` — **PASS**, 4,642 modules transformed; JS chunk warning at 521.72 kB.
- `cargo fmt --all -- --check` — **PASS** from `src-tauri`.
- `cargo test --workspace --locked --offline` — **PASS**, 44 passed, 0 failed.
- `cargo clippy --locked --offline --all-targets -- -D warnings` — **PASS**.
- `pnpm tauri build --no-bundle` — **PASS**, current x86-64 ELF generated.
- `pnpm tauri build --bundles deb,rpm --config '{"bundle":{"createUpdaterArtifacts":false}}'` — **PASS**, current DEB and RPM generated without updater payloads.
- `pnpm tauri build --bundles appimage --config '{"bundle":{"createUpdaterArtifacts":false}}'` with `XDG_CACHE_HOME` under `/tmp` — **BLOCKED**, download of `https://github.com/tauri-apps/binary-releases/releases/download/apprun-old/AppRun-x86_64` failed DNS.
- Current release binary launch — **BLOCKED**, exit 134 during GTK init. AF_UNIX connections to Wayland, X11, and DBus each returned `EPERM` in this process.
- `file`/`ar` on DEB and RPM — **PASS** for format recognition; DEB metadata and payload were readable. RPM installation/metadata parsing was not tested because no RPM utility is present.

Artifact names, exact sizes, and hashes are listed in `MULTIPLATFORM_BUILD_REPORT.md`.

No PKGBUILD was created because there is no verified source release URL/checksum available. Arch launch, window rendering, backup UI, dialogs, and notifications remain **BLOCKED/NOT TESTED** by sandbox socket restrictions.

## Native runtime validation — 2026-12-27

### Artifact inspection

| Check | Status | Evidence |
| --- | --- | --- |
| Linux executable architecture and permissions | PASS | `file` and `readelf -h` identify a 64-bit x86-64 ELF PIE (`DYN`); mode is `0755`; size is 11,541,944 bytes. |
| Dynamic library resolution | PASS | `ldd src-tauri/target/release/distromigrator` followed by a `not found` scan reported no unresolved libraries. |
| DEB artifact structure | PASS | `DistroMigrator_0.1.0_amd64.deb`, 6,316,878 bytes; `file` and `ar t` recognized a Debian 2.0 archive with control and data members. Control metadata reports `amd64`, version `0.1.0`, and GTK3/WebKitGTK 4.1 dependencies. It was not installed. |
| RPM artifact structure | PARTIAL | `DistroMigrator-0.1.0-1.x86_64.rpm`, 6,321,856 bytes; `file` recognizes RPM v3.0. RPM metadata inspection/install was unavailable because the `rpm` utility is absent. It was not installed. |

### Backup and restore checks

The following commands ran against the actual Rust backend, using its existing temporary-file tests; no tests were changed for this validation:

- `cargo test --locked --offline config_restore::tests` — PASS, 2 passed. Covers unsafe/traversal rejection and extraction into a new staging folder.
- `cargo test --locked --offline markdown::tests::backup_file_write_and_read_round_trip_in_a_temp_directory` — PASS, 1 passed. Exercises actual backup-file writing and reading in a temporary directory.
- `cargo test --locked --offline history::tests::backup_verification_checks_file_integrity_and_missing_files` — PASS, 1 passed. Checks valid integrity, changed contents, and missing files.
- The full current Rust suite previously passed: `cargo test --workspace --locked --offline` — 44 passed, 0 failed. Its restore coverage includes real temporary data, Unicode and spaced paths, content hash comparison, and Unix permission preservation.

These backend checks do not exercise the desktop UI or prove preservation of an already existing user file through an interactive failed restore. That scenario remains NOT TESTED at runtime.

### Desktop session attempt

The current release executable was launched again from the Codex command environment. It exited with status 134 before creating a usable window, with GTK reporting `Failed to initialize GTK`. Direct AF_UNIX connection probes to `/run/user/1000/wayland-1`, `/tmp/.X11-unix/X1`, and `/run/user/1000/bus` returned `EPERM`; `hyprctl` in this process timed out. The user separately supplied host-terminal evidence that `hyprctl version` works on Hyprland 0.57.2. The mismatch indicates the command sandbox cannot access session sockets; it does not verify application behavior on the host.

| Runtime item | Status |
| --- | --- |
| Native process/window startup and render | NOT TESTED (launch blocked before GTK initialization) |
| Wayland behavior on Hyprland | NOT TESTED |
| Navigation, dialogs, theme, keyboard, resize, notifications | NOT TESTED |
| UI-driven backup, verification, restore, invalid/corrupt handling | NOT TESTED |
| Application logs | PARTIAL — the launch stderr contains the GTK initialization panic; no GUI runtime log was produced. |

### Host-side manual verification

Run from a terminal inside the active Hyprland session:

```bash
cd ~/Projects/Work/DistroMigrator
./src-tauri/target/release/distromigrator
```

Confirm a window appears and renders; navigate with Tab/Enter; resize it; inspect both themes and relaunch; use the UI’s open/save dialogs; create a backup in a new temporary directory and verify it from history; restore a valid backup to a separate empty temporary destination and compare file hashes; try a corrupted copy and invalid backup while checking that a pre-existing sentinel file remains unchanged; inspect activity history; close and relaunch. Record any terminal stderr and compositor log errors. Until those observations are made, GUI and end-to-end desktop backup/restore remain NOT TESTED.
