# Final release readiness

Date: 2026-12-27

## Summary

**PARTIAL** — A production CSP and a development-only Vite CSP are configured and statically checked. Rust formatting, offline Cargo metadata parsing, updater-manifest syntax (from earlier validation), and one standalone integrity test passed. The current source has not completed a frontend or Rust build because this command environment cannot resolve npm or crates.io. The application was not launched, so native backup/restore, dialogs, activity logging, and Hyprland UI behavior are not verified.

No Docker commands were run in this phase. No dependencies or lockfiles were changed. No release was published.

## Exact commands and outcomes

| Command | Status | Evidence / result |
| --- | --- | --- |
| `node --version` | PASS | `v24.22.1` |
| `pnpm --version` | PASS | `12.8.1` |
| `rustc --version` | PASS | `rustc 1.100.1` |
| `cargo --version` | PASS | `cargo 1.100.1` |
| `getent ahosts registry.npmjs.org` | BLOCKED | No addresses returned in this execution environment. |
| `curl -Iv --connect-timeout 5 https://registry.npmjs.org/` | BLOCKED | curl error 6: Could not resolve host. |
| `getent ahosts index.crates.io` | BLOCKED | No addresses returned in this execution environment. |
| `curl -Iv --connect-timeout 5 https://index.crates.io/config.json` | BLOCKED | curl error 6: Could not resolve host. |
| `pnpm install --frozen-lockfile` | BLOCKED | Locked npm tarball downloads fail DNS; stopped during pnpm retry delay. |
| `cargo fetch --locked` (cwd `src-tauri`) | BLOCKED | Exit 101 fetching `cookie` required by locked `tauri v2.12.7`; crates.io DNS lookup failed. |
| `pnpm exec tsc --noEmit` | BLOCKED | Dependency hydration tried registry downloads and failed DNS before TypeScript execution. |
| `pnpm build` | BLOCKED | Dependency hydration failed DNS before TypeScript/Vite execution. |
| `cargo fmt --all -- --check` (cwd `src-tauri`) | BLOCKED | Cargo tried to write `/home/kazue/.rustup/update-hashes`, which is read-only here. |
| `/usr/bin/cargo-fmt fmt --manifest-path src-tauri/Cargo.toml --all -- --check` | PASS | Direct Rust formatter check passed. |
| `CARGO_NET_OFFLINE=true cargo test --workspace --locked` (cwd `src-tauri`) | BLOCKED | `cookie` is missing from the local Cargo cache; no project tests compiled. |
| `CARGO_NET_OFFLINE=true /usr/bin/cargo-clippy clippy --workspace --all-targets --locked -- -D warnings` | BLOCKED | Same missing `cookie` package. |
| `cargo metadata --manifest-path src-tauri/Cargo.toml --offline --no-deps --format-version 1` | PASS | Manifest metadata parsed without resolving dependencies. |
| `rustc --edition 2024 --test src-tauri/src/integrity.rs -o /tmp/distromigrator-integrity-test && /tmp/distromigrator-integrity-test` | PASS | 1 SHA-256 vector test passed in the real integrity module. |
| `node --check public/theme-init.js` | PASS | Externalized theme bootstrap has valid JavaScript syntax. |
| Python JSON/resource/CSP assertions on `src-tauri/tauri.conf.json` and `index.html` | PASS | Production CSP excludes remote sources and `unsafe-eval`; Vite localhost allowances appear only in `devCsp`; inline startup script is absent. |
| `git diff --check` | PASS | No whitespace errors. |
| `sha256sum pnpm-lock.yaml src-tauri/Cargo.lock` | PASS | Hashes match prior recorded values; `git diff --exit-code -- pnpm-lock.yaml src-tauri/Cargo.lock` succeeded. |
| `HYPRLAND_INSTANCE_SIGNATURE=<discovered instance> hyprctl version` | BLOCKED | Socket is visible and owned by UID 1000, but `hyprctl` reports “Couldn't set socket timeout (2)”. Current command environment lacks `WAYLAND_DISPLAY`, `HYPRLAND_INSTANCE_SIGNATURE`, and `DBUS_SESSION_BUS_ADDRESS`; `hyprctl instances -j` emits only `]` despite exit 0. |
| Native Tauri build and launch | BLOCKED | Tauri CLI link and Cargo dependencies are unavailable; current-source binary was not produced. |
| Backup create/verify/restore against current backend | NOT TESTED | No current backend binary or compiled Rust suite was available. |
| Native file dialogs, UI/Rust IPC, activity log, close/relaunch | NOT TESTED | No current application window launched. |
| Hyprland resize, keyboard navigation, notifications, launcher, reduced motion | NOT TESTED | Active compositor IPC was unavailable to the command process. |
| Linux AppImage/DEB/RPM current artifacts | NOT TESTED | Release workflow source was inspected; no current artifacts built or inspected. |
| Windows NSIS/MSI and Windows runtime | NOT TESTED | Requires Windows runner; no workflow run evidence. |
| Signed updater installation | NOT TESTED | No signed release artifacts or configured CI-secret run available. |
| Docker | NOT TESTED | Explicitly not used in this phase. |

## Security change

Production CSP now permits same-origin bundled scripts, Tauri IPC, and the local Tauri asset origins. It denies objects, remote scripts, and remote connections. `style-src 'unsafe-inline'` is retained because React and GSAP set runtime style attributes. The theme initialization code moved to `public/theme-init.js`, removing the only inline script found in the HTML entry. `devCsp` separately allows `http://localhost:1420` and `ws://localhost:1420` for Vite development; those allowances are absent from production `csp`.

These checks validate source structure and JSON only. Tauri schema acceptance and actual WebView enforcement remain NOT TESTED until a native build can run.

## Environment diagnosis

The failures are observed in the restricted command execution environment: DNS returns no registry addresses and HTTPS fails before a TLS connection. The filesystem sandbox also prevents Cargo’s rustup shim from writing to the user rustup directory. This evidence does not prove whether the unrestricted host network itself is healthy. No DNS settings, proxy settings, package versions, lockfiles, or socket permissions were changed.

Hyprland runtime sockets exist and are owned by the current UID. The command process does not inherit several session variables, and `hyprctl` times out even when given the discovered instance signature. This is an environment/session access blocker, not evidence of a DistroMigrator defect.

## Release gate

| Area | Status | Required evidence still missing |
| --- | --- | --- |
| Frontend | BLOCKED | Frozen dependency install, typecheck, and production build for current source. |
| Rust | BLOCKED | Locked fetch, full test suite, and Clippy. |
| Tauri/CSP | PARTIAL | Native config validation, WebView startup, IPC, dialog, and CSP enforcement. |
| Backup/restore | NOT TESTED | Real current-backend create/verify/restore tests with hashes, corruption, traversal, and interruption cases. |
| Hyprland | BLOCKED | Launch and interactive tests in an accessible Wayland session. |
| Linux release | NOT TESTED | Current AppImage, DEB, and RPM artifacts. |
| Windows release | NOT TESTED | Windows runner builds and runtime checks for NSIS/MSI. |
| Updater | NOT TESTED | Real signed payload, manifest validation, signature rejection, and installed upgrade. |
| Docker | NOT TESTED | Omitted by instruction in this phase. |

**Assessment:** Do not publish a release based on this run. The dependency/network boundary prevents the required build and runtime verification.

## Latest host validation attempt

The user reports that npm and crates.io DNS resolution works on the host. In this Codex command process, `getent` returned no registry addresses, npm curl failed with exit 6, pnpm could not fetch locked tarballs, and `cargo fetch --locked` exited 101 while fetching `cookie` for `tauri v2.12.7`. This distinguishes the observed blocker to the command environment; it does not invalidate the user’s independent host check. Frozen install did not change lockfiles.

Additional outcomes: current `node_modules/.bin` is absent; normal Cargo formatting is blocked by its read-only rustup update-hash path, while the direct formatter previously passed. Hyprland socket access still times out from this process. Workflow YAML parses, and workflow configuration requests Linux AppImage/DEB/RPM and Windows NSIS/MSI, but no current artifacts were built. Docker was not tested. The old binaries in `target/` were not run because they predate the current source.

### Command results from the latest pass

| Command | Status | Evidence |
| --- | --- | --- |
| `pnpm exec tsc --noEmit` | BLOCKED | pnpm attempted to hydrate packages and npm registry DNS failed before TypeScript executed. |
| `pnpm build` | BLOCKED | Same package hydration/DNS failure before the production build. |
| `CARGO_NET_OFFLINE=true cargo test --workspace --locked` (cwd `src-tauri`) | BLOCKED | Exit 101: missing cached `cookie` required by locked Tauri 2.12.7. |
| `CARGO_NET_OFFLINE=true /usr/bin/cargo-clippy clippy --workspace --all-targets --locked -- -D warnings` (cwd `src-tauri`) | BLOCKED | Exit 101 for the same missing package. |
| `/usr/bin/cargo-fmt fmt --manifest-path src-tauri/Cargo.toml --all -- --check` | PASS | Formatter passed. |
| `cargo metadata --manifest-path src-tauri/Cargo.toml --locked --offline --no-deps --format-version 1` | PASS | Manifest metadata parsed only; no compilation. |
| `python3` PyYAML parse of validation/release workflows | PASS | Workflow YAML parsed. No hosted workflow ran. |
| `git diff --check` | PASS | No whitespace errors. |
| Static source security inspection | PARTIAL | Reviewed argument arrays/package validation and backup integrity/traversal/symlink guards. Dynamic tests remain blocked. |
| Native Tauri build/startup and safe backup/restore scenarios | NOT TESTED | No current-source executable was built. |


## Multiplatform build follow-up — 2026-12-27

This later run supersedes earlier blocked Rust/frontend results where dependencies were available locally. `pnpm exec tsc --noEmit`, `pnpm build`, Rust format, `cargo test --workspace --locked --offline` (44 passed, 0 failed), and strict Clippy passed. A current Linux Tauri ELF was built. Arch-host DEB/RPM bundles were generated and format-checked; they are not Ubuntu/Fedora install tests. AppImage was blocked fetching AppRun from GitHub. Current binary launch was blocked because the Codex process gets `EPERM` connecting to the Wayland, X11, and DBus sockets.

The supplied Clippy diagnostics and test failures were fixed; details, bundle sizes/checksums, and exact commands are in `MULTIPLATFORM_BUILD_REPORT.md`. New platform-specific reports: `ARCH_BUILD_REPORT.md`, `UBUNTU_BUILD_REPORT.md`, `FEDORA_BUILD_REPORT.md`, and `WINDOWS_BUILD_REPORT.md`. The manual platform workflow has four jobs and was YAML-parsed but not run. Automatic tag-triggered release publishing is disabled; no workflow was dispatched and no artifacts were uploaded.

| Area | Current status |
| --- | --- |
| Frontend TypeScript/build | PASS |
| Rust format/tests/Clippy | PASS |
| Linux Tauri binary build | PASS |
| Backup temp-file creation/verification/staging tests | PASS (unit tests against real temporary files) |
| Arch DEB/RPM generation and format inspection | PASS on Arch; not target-distro install validation |
| AppImage | BLOCKED by AppRun download DNS |
| GUI startup/rendering | BLOCKED by sandbox AF_UNIX `EPERM` |
| Ubuntu-native packages/runtime | NOT TESTED |
| Fedora-native packages/runtime | NOT TESTED |
| Windows NSIS/MSI/runtime | NOT TESTED |
| Signed updater | BLOCKED; private key unavailable |

## Current checkout rerun after user-provided terminal output

The user supplied a successful host-terminal `hyprctl version` result for Hyprland 0.57.2. In this Codex process, the session variables are present but `hyprctl` still times out; AF_UNIX probes to Wayland/X11/DBus return `EPERM`. Launching the current ELF again exits 134 during GTK initialization. Therefore GUI launch is still BLOCKED specifically in this execution environment, while the user’s host-side Hyprland IPC check is positive evidence from outside it.

The user’s pasted 42-test/three-failure output is from before the current fixes. Fresh current-checkout results: `cargo test --workspace --locked --offline` **44 passed, 0 failed**; strict Clippy **PASS**; TypeScript **PASS**; production frontend build **PASS** (521.72 kB chunk warning persists). The application has not been visually or interactively verified.

## Native desktop runtime validation — 2026-12-27

This is the latest runtime pass and supersedes the earlier wording above that said current artifacts and backend backup tests were not available. The desktop socket restriction remains.

| Check | Status | Actual result |
| --- | --- | --- |
| Executable architecture/permissions | PASS | Current `src-tauri/target/release/distromigrator` is an x86-64 ELF64 PIE, executable mode `0755`, 11,541,944 bytes. `file` and `readelf -h` were inspected. |
| Shared library dependencies | PASS | `ldd` plus `rg 'not found'` found no unresolved libraries. |
| DEB generation/format | PASS | Current `DistroMigrator_0.1.0_amd64.deb` is 6,316,878 bytes; Debian archive members and control metadata were inspected. It was not installed. |
| RPM generation/format | PARTIAL | Current `DistroMigrator-0.1.0-1.x86_64.rpm` is 6,321,856 bytes and identified as RPM v3.0. No RPM utility was available to inspect metadata or install it. |
| Config restore tests | PASS | `cargo test --locked --offline config_restore::tests`: 2 passed, including unsafe/traversal rejection and staging extraction. |
| Backup file round trip | PASS | `cargo test --locked --offline markdown::tests::backup_file_write_and_read_round_trip_in_a_temp_directory`: 1 passed against a real temporary file. |
| Backup integrity/history | PASS | `cargo test --locked --offline history::tests::backup_verification_checks_file_integrity_and_missing_files`: 1 passed, including changed and missing backup cases. |
| Full Rust suite | PASS | `cargo test --workspace --locked --offline`: 44 passed, 0 failed (from current checkout). |
| Application process launch | BLOCKED | Launch exited 134 before a window; GTK stderr said `Failed to initialize GTK`. AF_UNIX probes to Wayland, X11, and DBus returned `EPERM` in this tool environment. |
| Actual Hyprland window/UI | NOT TESTED | The host-terminal `hyprctl version` result was supplied by the user, but the app could not connect from the sandbox. No window was observed. |
| UI dialogs/navigation/theme/notifications | NOT TESTED | Requires an accessible GUI session. |
| UI backup and restore with existing-file safety | NOT TESTED | Backend temporary-file tests passed; interactive end-to-end UI flow and failed-restore sentinel preservation were not observed. |
| Runtime logs | PARTIAL | Only the GTK initialization panic was captured on launch stderr; no application window or application-level runtime log existed to inspect. |

Exact artifact commands and manual steps are recorded in `ARCH_BUILD_REPORT.md`. The manual command is `cd ~/Projects/Work/DistroMigrator && ./src-tauri/target/release/distromigrator` from a terminal running inside the active Hyprland session. Then test rendering, keyboard navigation, resizing, theme/relaunch, open/save dialogs, backup creation and history verification, valid restore to a separate temporary destination with hashes, corrupted/invalid backup rejection while checking a pre-existing sentinel file, and close/relaunch. Capture terminal stderr if startup or IPC fails.

**Release assessment remains PARTIAL.** Native compilation, dependency resolution, current Arch bundle generation, and backend backup/integrity tests have evidence. The GUI launch and interactive workflows are still unverified because this execution process is denied access to the desktop sockets. RPM installation was not tested; Ubuntu/Fedora/Windows-native builds and runtime remain unverified; AppImage and signed updater remain blocked as stated above. Do not treat this report as production approval.
