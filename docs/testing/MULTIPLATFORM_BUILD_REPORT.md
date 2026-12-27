# Multi-platform build report

Date: 2026-12-27

## Summary

**PARTIAL.** Frontend validation and the Rust test/Clippy suite pass. A current-source Linux Tauri binary and Arch-host-generated DEB/RPM bundles were built. The application could not initialize GTK in the Codex process because that process receives `EPERM` connecting to the Wayland, X11, and DBus Unix sockets. Ubuntu/Fedora-native builds and Windows installers have not run. AppImage generation is blocked by a GitHub download DNS failure. No release was published and no system packages were installed or removed.

## Environment and commands

| Command / check | Status | Actual result |
| --- | --- | --- |
| `node --version` / `pnpm --version` | PASS | Node `v24.22.1`, pnpm `12.8.1`. |
| `rustc --version` / `cargo --version` | PASS | `1.100.1` for both. |
| `pkg-config --modversion gtk+-3.0 webkit2gtk-4.1` | PASS | GTK `3.24.52`, WebKitGTK `2.54.4`. |
| `pnpm install --frozen-lockfile` | BLOCKED | This command process cannot resolve npm registry hosts; it stopped during pnpm retry delay. Lockfile stayed unchanged. |
| `pnpm exec tsc --noEmit` | PASS | Completed with no diagnostics after local dependency links were available. |
| `pnpm build` | PASS | Vite transformed 4,642 modules and emitted production assets. It reports the existing 521.72 kB JS chunk warning. |
| `cargo fetch --locked --offline` | BLOCKED | Linux dependencies were available, but fetch reported uncached Windows target crate `windows-sys v0.61.2`. Earlier online fetch attempts in this command environment failed crates.io DNS. |
| `cargo fmt --all -- --check` (cwd `src-tauri`) | PASS | Formatting check passed after applying rustfmt. |
| `cargo test --workspace --locked --offline` (cwd `src-tauri`) | PASS | 44 passed, 0 failed; main and doc-test targets had 0 tests. |
| `cargo clippy --locked --offline --all-targets -- -D warnings` (cwd `src-tauri`) | PASS | Finished without warnings. |
| `pnpm tauri build --no-bundle` | PASS | Current Linux Tauri binary built. |
| `pnpm tauri build --bundles deb,rpm` | FAIL | Both bundles were generated, then the command exited because updater artifacts are configured as signed and no private signing key was supplied. |
| `pnpm tauri build --bundles deb,rpm --config '{"bundle":{"createUpdaterArtifacts":false}}'` | PASS | Local package verification completed without generating updater payloads or changing repository config. |
| `XDG_CACHE_HOME=/tmp/distromigrator-appimage-cache pnpm tauri build --bundles appimage --config '{"bundle":{"createUpdaterArtifacts":false}}'` | BLOCKED | Tauri tried downloading `AppRun-x86_64` from GitHub and failed DNS lookup. No AppImage was produced. |
| Current binary startup | BLOCKED | Exit 134 at GTK initialization. Python AF_UNIX probes to `/run/user/1000/wayland-1`, `/tmp/.X11-unix/X1`, and `/run/user/1000/bus` each fail with `PermissionError(1, 'Operation not permitted')`. This is a sandbox boundary, not proof of a product GTK defect. |
| `python3` PyYAML parse of platform workflow | PASS | Four jobs parsed: Ubuntu, Fedora, Arch, and Windows. This is not a hosted workflow run. |

## Fixes from the provided Clippy output and executed tests

- Collapsed nested installer and Slackware archive conditions.
- Replaced fixed `chunks_exact` SHA-256 block iteration with `as_chunks`; corrected the four-byte array conversion.
- Simplified UTF-8 byte length and Gentoo character trimming.
- Removed a recursion-only parameter, replaced an unnecessary unwrap, and made Slackware manager selection explicit.
- Moved Markdown tests below production items.
- Fixed config extraction’s file/directory collision check, which treated a path as a collision with itself.
- Made missing Markdown blocks report a missing block rather than a generic count error.
- Corrected the Nix install-plan test expectation to account for the `nixpkgs#` selector.
- Added tests that write/read a real temporary Markdown backup, verify missing/corrupt backups, and restore a 1 MiB file plus a Unicode path containing spaces with SHA-256 content comparison and Unix mode `0600` verification.

The first full Rust test run had 3 failures; all 3 were addressed and the final run passed all 44 tests.

## Artifacts generated on Arch

| Artifact | Result | Size | SHA-256 |
| --- | --- | ---: | --- |
| `src-tauri/target/release/distromigrator` | ELF x86-64, current source | 11,541,944 bytes | `71ea1dc7a013c31b0a5a59cd358ecea203fae63567677cd47105487665ce2733` |
| `src-tauri/target/release/bundle/deb/DistroMigrator_0.1.0_amd64.deb` | `file` recognizes Debian binary package v2.0; `ar` members and payload listed; control metadata read | 6,316,878 bytes | `6263344dfd8301b9efb23c04aeedb950aa1f557f87f3e55eac1687283e13fdf1` |
| `src-tauri/target/release/bundle/rpm/DistroMigrator-0.1.0-1.x86_64.rpm` | `file` recognizes RPM v3.0 binary; no RPM inspection utility is installed | 6,321,856 bytes | `8d0d118be03b08dcf73637cd9ad15fc410cfb528ebaa3c8aa1481c1ee252e4c3` |

The DEB control file identifies package `distro-migrator`, version `0.1.0`, architecture `amd64`, with dependencies `libwebkit2gtk-4.1-0` and `libgtk-3-0`. Neither package was installed on the host. These were generated on Arch and are not Ubuntu/Fedora installation tests.

## Workflow changes

Added `platform-builds.yml`, manually dispatched only, with native Ubuntu and Windows hosted jobs and Fedora/Arch self-hosted jobs. It checks artifact existence and does not upload artifacts or publish releases. Fedora and Arch jobs require self-hosted runners labeled `fedora` and `arch`, respectively; none were available in this environment. Removed the tag-push trigger from the existing release workflow, so release publishing is not automatic. The remaining manual release workflow was not run.

## Remaining blockers

- Codex’s network sandbox still blocks registry DNS despite the user’s host-level connectivity check. Full pnpm frozen install and uncached Windows Cargo target fetch are unverified here.
- Unix socket syscalls are denied in the Codex process. Current binary launch and Wayland/X11 GUI checks remain blocked.
- AppImage requires the GitHub-hosted AppRun download, which cannot resolve here.
- Ubuntu-native and Fedora-native packages, Windows NSIS/MSI, Windows startup, RPM install/metadata inspection, and hosted CI have not been run.
- Signed updater artifacts require the real private CI key; no key was generated or committed.
- No Arch PKGBUILD exists. Creating one requires a verified release source and checksum; none was available in this run.

**Release readiness: PARTIAL.** Builds, unit coverage, and local DEB/RPM format checks improved, but target-native runtime and Windows/Fedora/Ubuntu tests remain outstanding.
