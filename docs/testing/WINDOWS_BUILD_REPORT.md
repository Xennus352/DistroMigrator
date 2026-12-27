# Windows build report

Date: 2026-12-27

## Status

**NOT TESTED on Windows.** No Windows runner or VM was available to this execution. NSIS/MSI installers, Windows startup, dialogs, registry scanning, permissions, path handling, file replacement, backup/restore, and Windows 10/11 behavior have not been executed.

`cargo fetch --locked --offline` reports `windows-sys v0.61.2` is not cached, so this host cannot complete an offline Windows-target fetch. This is not a Windows compilation result.

The manual platform workflow defines a `windows-2022` job that runs frozen pnpm install, TypeScript/build, Rust format/tests/Clippy, and builds/checks NSIS/MSI bundles without updater payloads. It was not dispatched. Existing manual release workflow uses Windows runner for NSIS/MSI and signed updater assets, but was not run.

No release or artifact upload was performed. Real updater signing still requires configured private CI secrets; no signing key was generated or committed.
