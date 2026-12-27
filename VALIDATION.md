# DistroMigrator validation

## Current source and product check — 2026-12-27

The current source includes backup schema 2 integrity validation, safer restore/config extraction, Nix profile and Slackware inventory handling, checked package execution, first-run onboarding, persistent backup metadata/verification, activity-log export, and a configured Linux/Windows release workflow. The Sculta emblem remains in place. The release workflow and updater manifest are configured but have not run against real release assets.

Actual results and limits are in [the autonomous testing report](docs/testing/AUTONOMOUS_TEST_REPORT.md). In summary, TypeScript, the frontend production build, Rust formatting, and an isolated updater-manifest fixture passed. Cargo tests and Clippy are blocked by uncached `cookie` and crates.io DNS failure. The Docker client exists, but the Desktop socket is missing and `/var/run/docker.sock` denies access; no container images were used or distro tests run. `pnpm audit` is blocked by npm registry DNS. CI has not run.

Follow-up validation also ran `docker version`, `docker info`, `docker context ls`, `docker ps`, and `docker run --rm hello-world`. Docker Desktop's user-owned socket is now present, but the restricted command environment still gets permission denied; the default socket is denied too. No image or container ran. Frozen pnpm install and Cargo fetch were retried, but npm and crates.io DNS remain unavailable. `node_modules/.bin` is absent after pnpm's retry and could not be recreated offline. The current Rust suite has 43 test functions and remains blocked before compilation. See [the Docker report](docs/testing/DOCKER_TEST_REPORT.md) and [the autonomous report](docs/testing/AUTONOMOUS_TEST_REPORT.md). Compatibility claims remain at the statuses in [README.md](README.md#compatibility-status); this project is not production-ready yet.

## Earlier workspace check — 2026-12-27

This section records an earlier revision and does not describe the current source status above.

- Added native package detection, scan parsing, install plans, and restore coverage for Void/XBPS and Gentoo/Portage. These paths have parser and plan tests, but no Void or Gentoo runtime test has been run on this host.
- Added manager-specific install argument validation so Portage set names cannot be supplied as package atoms. The Linux install plan now allows longer builds for Portage.
- Added `.github/workflows/validate.yml` to run frontend build, Rust formatting, and Rust tests on Ubuntu and Windows for pushes and pull requests. No hosted workflow has run from this workspace.
- The TypeScript check (`./node_modules/.bin/tsc --noEmit`) and production frontend build (`./node_modules/.bin/vite build`) pass after these changes.
- Rust source formatting passes with `/usr/bin/rustfmt --edition 2024 --check src/installer.rs src/restore.rs`.
- Added regression tests for unknown cross-platform package IDs, unknown Linux families with a detected manager, supported native install plans, and rejected package arguments. The Rust tests could not run: `cargo test --offline --locked` needs the uncached `cookie` crate for Tauri 2.12.7, and crates.io DNS is unavailable.
- Native Linux and Windows installation, Windows packaging, distribution-specific package availability, and signed update delivery were not exercised in this session. Release readiness requires those checks on representative target systems.
- The browser preview imports and exports a valid Markdown backup but never installs packages.
- The overview emblem was generated from `public/brand/migration-mark.sculta` with Sculta strict mode. All three parts reported `WT=ok` and `NM=0`; the scene was exported as GLB and an ISO PNG preview.

## Earlier check — 2026-12-02

This section is historical. Its installed-package and distribution claims were superseded by the current compatibility matrix.

## Implemented

- Background detection, package scans, runtime probes, registry checks and installation commands share a Windows `CREATE_NO_WINDOW` process launcher. Elevated requirement PowerShell is also hidden; Windows may still request UAC approval for installations.
- Startup system detection is silent. Progress notices do not ring at start; completion can ring once, with a short cooldown. Blocked audio is discarded instead of being replayed on a later click.
- Automatic requirement installation now defaults to off. An existing explicit Settings preference is preserved.
- WinGet export allows three minutes rather than one, supports a UTF-8 BOM and reports exit details. The registered WinGet executable can be found even when the desktop process PATH lacks its WindowsApps location.
- If Windows package managers yield no apps, local uninstall registry entries provide an offline inventory, with versions. Those display names are exported but cannot be selected as verified installation IDs.
- Scoop list parsing ignores its heading and preamble. Configuration discovery matches mixed-case Windows IDs such as Git.Git.
- Linux-to-Windows aliases use WinGet only. Unknown OS-specific package names are left unselected. Native Windows manager names and portable ecosystem package names are preserved.
- Enterprise RPM distributions are classified with the Fedora/DNF family.
- Tauri launcher, shortcut, installer and platform icons were regenerated from public/dm.png, padded to a square. The browser favicon MIME type is corrected.

## Verified locally

- TypeScript type check and production frontend build passed.
- 16 Rust tests passed, including an actual Arch Linux package scan, Markdown export/import round trip, offline Windows inventory parser, Scoop parser, Windows-to-Linux and Linux-to-Windows previews, and command plans for APT, Pacman, DNF, Zypper and apk.
- Linux DEB and RPM production packaging checked separately. These are local unsigned validation installers, not a published release or signed update.
- A Windows-only regression test checks that a background PowerShell process has no console window. It is included for the existing Windows CI job; it has not run locally.

## Limits and release checks

Windows 10/11 startup, notification playback, WinGet source initialization and actual software installation still require a Windows machine. Local Windows cross-compilation could not complete because the MinGW C compiler is absent. No Windows installer containing these fixes was built here.

The Markdown format works across OSes, but applications must be available in target repositories and may need different names. Unknown mappings require review. Configuration contents are stored in the backup and applied manually; this is not an image of installed application binaries. Detected runtime versions are inventory, not a promise to install the identical runtime version on another OS.

System-package support covers APT, Pacman, DNF, Zypper and apk families. NixOS, Gentoo, Void and Slackware lack native package scanners/installers. GTK/WebKitGTK, libc, architecture and OS versions also constrain the distributed binary; a glibc Linux package is not a universal Linux or Alpine/musl build.

Existing root-owned node_modules and dist/assets prevented the normal pnpm build. Validation used the existing local tools directly and wrote dist-verified; Tauri packaging used that frontend via a temporary command-line configuration. Old output and dependencies were not removed. Build output remains under src-tauri/target. Existing signature files from older builds must not be used with regenerated installers.

To release Windows fixes, run the existing Windows build workflow, test installed copies on Windows 10 and 11, update the release version and sign the resulting artifacts before publishing.

References: [WinGet export](https://learn.microsoft.com/windows/package-manager/winget/export), [WinGet requirements](https://learn.microsoft.com/windows/package-manager/winget/), [Tauri prerequisites](https://tauri.app/start/prerequisites/).

## Final local installer checksums (SHA-256)

- `DistroMigrator_0.1.0_amd64.deb`: `dda736b686e3b428a5b38e164662046ae08ee34999a1f5a116e8c6fb8df0b69d`
- `DistroMigrator-0.1.0-1.x86_64.rpm`: `201338e8efbcfaf2982f7e2be4f4b9a26d204a859848930c2b7e6a3d311a826c`
