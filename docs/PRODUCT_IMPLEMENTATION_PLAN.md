# DistroMigrator product and release plan

## Audit snapshot — 2026-12-27

The project is a Tauri v2 desktop application with a React/TypeScript interface and Rust backend. The workspace already has a polished visual language, the Sculta emblem, page transitions, light/dark themes, reduced-motion settings, Linux/Windows detection, package scans, Markdown backup import/export, restore previews, package installation progress, signed updater verification, and a GitHub Actions validation workflow.

The current backup format and package execution code have received recent safety hardening, but the full Cargo suite is blocked in this environment because the `cookie` crate is not cached and crates.io DNS fails. The Docker CLI is installed, but both configured Docker daemon sockets reject access for this user. No distro container has been started. Hosted CI has not run for the current revision.

Product gaps found in the current UI and backend:

- There is no first-launch onboarding or explicit compatibility summary.
- There is no durable, verifiable backup history.
- Settings do not export a diagnostic report; there is no application log export pipeline.
- Release configuration targets `all`, while CI currently builds the application without bundles on Linux and Windows. There is no release-artifact workflow, checksum generation, or Flatpak manifest.
- Existing update configuration requires signed updates, but this checkout has no evidence of a release signing key or published signed update artifacts.
- macOS configuration exists, but there is no macOS validation result.
- The Astra reference is a prompt collection for cinematic websites, not an application design system. Its motion pacing, responsive composition, and reduced-motion principles can inform the workspace without copying its branding or artwork.

## Prioritized implementation stages

1. **Trust and first run:** add a short, dismissible onboarding flow; explain detected platform compatibility and the read-only scan / reviewed restore model; preserve the selected theme and onboarding completion across upgrades.
2. **Backup lifecycle:** persist metadata for backups actually saved by the user; expose history and integrity verification; report missing, modified, legacy, or verified files distinctly. Keep backup content in the user-selected file and never report a restore as complete when only a plan exists.
3. **Diagnostics and polish:** add a user-exportable diagnostic snapshot with app/system/version and compatibility details; make clear which data is included. Improve error recovery and responsive/keyboard behavior where audit finds concrete gaps. Do not label a system snapshot as application logs.
4. **Release engineering:** scope Tauri bundles by OS; add Linux AppImage/DEB/RPM and Windows NSIS/MSI build jobs; add release automation, checksums, and notes; keep updater private keys in repository secrets. Add Flatpak only after its manifest and permissions can be validated. Do not publish DMG support without a macOS runner/test.
5. **Validation:** run frontend, Rust, security, bundle and isolated distro checks. Record exact image tags and actual outcomes. If Docker or dependency access remains blocked, mark those checks unverified and keep the product out of a production-ready status.

## Compatibility baseline

See `README.md` for the package-manager matrix. Current local evidence is limited to frontend type/build checks and a standalone SHA-256 test. Backend Cargo tests, native bundle builds, Windows installed-app tests, distribution-container tests, and hosted workflows remain unverified until they execute successfully.

## Progress in this workspace pass

- Stage 1: implemented the two-step first-run guide, live detected-system summary, persistent completion preference, keyboard-dismiss behavior, and reduced-motion fallback.
- Stage 2: implemented app-data backup metadata history and explicit backup file verification. Configuration restore remains a user-reviewed staging workflow.
- Stage 3: implemented a capped persisted activity log and reviewable Markdown export with a privacy note. Frontend and native progress/error messages feed the log; a system crash log collector is not implemented.
- Stage 4: added Linux and Windows release jobs, signing-secret wiring, updater manifest generation, release notes, and checksums. Flatpak and macOS remain out of the release matrix.
- Stage 5: TypeScript, production frontend build, Rust format, and a manifest fixture passed. Cargo, registry audit, Docker, native bundle, and hosted CI checks are blocked or unverified as recorded in `docs/testing/AUTONOMOUS_TEST_REPORT.md`.

## Follow-up validation attempt

Docker Desktop is now open and its socket exists with the current user as owner, but this command environment still cannot connect to the socket. `docker run --rm hello-world` fails before image lookup. The same failure affects the default `/var/run/docker.sock` endpoint. No socket permissions were changed. The frozen pnpm install and Cargo fetch were retried; npm and crates.io DNS remain unavailable, and the required Rust crate `cookie` is still uncached. See `docs/testing/DOCKER_TEST_REPORT.md` for the command-by-command evidence.

The release workflow now calls and depends on `validate.yml`; it cannot publish unless validation, Linux, and Windows jobs all pass. Hosted workflow execution is still unverified.

## Arch + Hyprland execution update

The real Arch host package database was inspected read-only (152 explicit Pacman package names; no malformed names), but the Rust application scanner could not run. Native prerequisites GTK, WebKitGTK 4.1, AppIndicator, and librsvg are installed. The Tauri CLI dependency is missing from local pnpm links; npm and crates.io hostnames cannot resolve from the restricted shell and no proxy is configured. Hyprland IPC also fails from the tool process. The existing native binary is dated before the current source and was not used as current-source validation. See `docs/testing/ARCH_HYPRLAND_TEST_REPORT.md` for detailed statuses.

This phase did not use Docker, as requested. No source defect was proven in the checks that could execute. Full backup/restore, Pacman backend, current Tauri launch, GUI interaction, native bundle, Windows, and updater tests remain unverified or blocked.


### Arch + Hyprland release gate

The 2026-12-27 host run is documented in `docs/testing/ARCH_HYPRLAND_TEST_REPORT.md`. Frontend dependency restoration, Cargo compilation, actual Tauri launch, and Hyprland IPC are blocked by sandbox DNS/socket access. Pacman was only inspected with a read-only host command; backend scanning was not verified. That report initially found `app.security.csp` unset. The later final blocker-resolution update below configures production and development CSP values; native validation remains blocked. No Linux bundle, Windows installer, or signed update was validated from current source.


## Final blocker-resolution update — 2026-12-27

A restrictive production CSP and separate Vite-only `devCsp` are now configured in `src-tauri/tauri.conf.json`. The inline theme bootstrap was moved to `public/theme-init.js`; static syntax, JSON, and policy-separation assertions pass. Native WebView enforcement is not tested. Dependency restoration still fails because this command environment cannot resolve npm or crates.io; the exact `cookie` Cargo failure, Hyprland IPC diagnosis, unchanged lockfile hashes, and all current results are in `docs/testing/ARCH_HYPRLAND_TEST_REPORT.md`. This remains a release blocker; no current native app launch or backup/restore integration was verified.

## Latest host validation attempt

The user verified registry DNS on the host, but the current Codex command process still receives DNS failures for npm and crates.io. The frozen install stopped on unavailable npm tarballs; Cargo fetch exited 101 for locked `cookie` under Tauri 2.12.7. The current frontend and Rust suite therefore could not be run from this process. The actual current-source native binary and backup/restore workflows remain unverified. Linux and Windows artifact settings were inspected only; no artifact was built. Detailed command output and statuses are in `docs/testing/ARCH_HYPRLAND_TEST_REPORT.md` and `docs/testing/FINAL_RELEASE_READINESS.md`.


## Multi-platform verification follow-up

The latest Arch pass fixed the provided Clippy warnings and three Rust test failures, added temporary-file backup verification coverage, and passed frontend checks, all 44 Rust tests, and strict Clippy. It built a current Linux Tauri binary and Arch-host DEB/RPM bundles. The GUI launch is blocked by Codex sandbox socket policy, AppImage by AppRun download DNS, and Ubuntu/Fedora/Windows native results remain untested. A manually dispatched four-platform build workflow was added; Fedora/Arch require self-hosted runners and no workflow run is claimed. Automatic tag-triggered publishing was removed. See the platform reports in `docs/testing/`.
