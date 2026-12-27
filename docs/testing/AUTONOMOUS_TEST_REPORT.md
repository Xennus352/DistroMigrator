# Autonomous DistroMigrator test report

Date: 2026-12-27
Workspace: `/home/kazue/Projects/Work/DistroMigrator`

## Status key

- **PASS** — command or behavior was executed and completed successfully.
- **FAIL** — an executed test found a product defect.
- **BLOCKED** — execution could not reach the test because a required local service, dependency, or platform was unavailable.
- **NOT TESTED** — no successful execution evidence exists.

## Environment inspection

| Check | Result |
| --- | --- |
| `docker --version` | PASS — Docker version 29.10.1, build `c48360f51c` |
| `docker compose version` | PASS — Docker Compose v5.6.1 |
| `docker info --format '{{.ServerVersion}}'` | BLOCKED — permission denied at `unix:///home/kazue/.docker/desktop/docker.sock` |
| `docker --context default info --format '{{.ServerVersion}}'` | BLOCKED — permission denied at `unix:///var/run/docker.sock` |
| `docker context ls` | Desktop context points to a missing socket; default context points to the inaccessible `/var/run/docker.sock` |
| Docker socket inspection | `/home/kazue/.docker/desktop/docker.sock` does not exist. `/var/run/docker.sock` is `srw-rw---- nobody:nobody`; the current user is in group `nobody`, but the daemon still denied access. |
| Host OS | Arch Linux, rolling |
| `rustc --version` | PASS — rustc 1.100.1 |
| `cargo --version` | PASS — cargo 1.100.1 |
| `node --version` | PASS — v24.22.1 |
| `pnpm --version` | PASS — 12.8.1 |

The Docker client works but neither daemon endpoint is usable by this process. No image was pulled, no container was launched, and no host package installation was attempted. The daemon permission failure needs to be corrected in the development environment before the requested distro matrix can execute.

## Executed checks

| Command | Result |
| --- | --- |
| `./node_modules/.bin/tsc --noEmit` | PASS — no TypeScript diagnostics |
| `./node_modules/.bin/vite build` | PASS — 4,642 modules transformed; output JS is 521.72 kB and Vite emitted its >500 kB chunk warning |
| `/usr/bin/cargo-fmt fmt --manifest-path src-tauri/Cargo.toml --all -- --check` | PASS — Rust formatting is clean |
| Python YAML parse for `.github/workflows/validate.yml` and `.github/workflows/release.yml` | PASS — both workflows parsed |
| `node --check scripts/generate-updater-manifest.mjs` | PASS |
| Manifest fixture: `node scripts/generate-updater-manifest.mjs <temp-dir> v9.8.7 Example/Repo` plus JSON assertions | PASS — Linux and Windows entries and signatures were emitted. The first fixture run exposed a signature-file filtering bug; the script was fixed and the fixture passed on rerun. |
| `rustc --edition 2024 --test src-tauri/src/integrity.rs -o /tmp/distromigrator-integrity-test && /tmp/distromigrator-integrity-test` | PASS — 1 standalone SHA-256 vector test passed earlier in this work session. |
| `cargo test --offline --locked` | BLOCKED — `cookie` required by locked `tauri v2.12.7` is not cached |
| `cargo test --locked` | BLOCKED — crates.io DNS lookup failed while fetching `cookie` (`Could not resolve host: index.crates.io`) |
| `/usr/bin/cargo-clippy clippy --locked --all-targets` | BLOCKED — same crates.io DNS failure fetching `cookie` |
| `cargo fmt --all` | BLOCKED through Cargo’s rustup shim because `/home/kazue/.rustup/update-hashes` is read-only. Direct `/usr/bin/cargo-fmt` passed the format check. |
| `pnpm audit --audit-level high` | BLOCKED — npm audit endpoint DNS lookup failed for `registry.npmjs.org` |
| `pnpm tauri build --no-bundle` | BLOCKED — pnpm retried package downloads and supply-chain metadata from `registry.npmjs.org`; DNS failed for packages including `@jridgewell/trace-mapping@0.3.31` and `@fontsource-variable/inter@5.3.1`. The attempt was stopped after repeated DNS retries, before Tauri/Cargo compilation. |
| `pnpm install --offline --frozen-lockfile --trust-lockfile --store-dir /home/kazue/Projects/Work/DistroMigrator/node_modules/.pnpm-store/v11 --package-import-method copy` | BLOCKED — the local store lacks `@tauri-apps/api@2.12.5` (`ERR_PNPM_NO_OFFLINE_TARBALL`). The global store attempt similarly lacked `@jridgewell/trace-mapping@0.3.31`. `node_modules/.bin` is currently absent; restoring dependencies requires npm registry access. |
| Hosted GitHub Actions | NOT TESTED — neither validation nor release workflows have run for this revision |
| Native Tauri build/package | BLOCKED — Cargo dependency resolution cannot complete in this environment |

The repository contains 44 Rust unit/integration test functions, including new activity-log overwrite and extension-validation regressions. They were not run as a suite because dependency resolution stopped before compilation. No new successful Rust test result is claimed for the backup-history or Windows file-replacement changes.

## Docker distribution matrix

**No distro image tags were selected or used.** Every row is blocked by the daemon access failure above; the report does not silently substitute images or infer runtime results from parsers.

| Distribution requested | Exact image tag used | Actual application test result |
| --- | --- | --- |
| Ubuntu | None | BLOCKED — no container started |
| Debian | None | BLOCKED — no container started |
| Arch Linux | None | BLOCKED — host is Arch, but a host run is not a container test |
| Fedora | None | BLOCKED — no container started |
| Rocky Linux | None | BLOCKED — no container started |
| AlmaLinux | None | BLOCKED — no container started |
| openSUSE | None | BLOCKED — no container started |
| Alpine Linux | None | BLOCKED — no container started |
| Void Linux | None | BLOCKED — no container started |
| Gentoo | None | BLOCKED — no container started |
| NixOS | None | BLOCKED — no container started |
| Slackware | None | BLOCKED — no container started |

## Requested migration scenarios

Ubuntu → Debian, Debian → Ubuntu, Arch → Fedora, Fedora → Ubuntu, Ubuntu → Arch, openSUSE → Ubuntu, Alpine → Debian, Void → Ubuntu, Gentoo → Fedora, and NixOS → Ubuntu were all **BLOCKED / NOT TESTED**. No source or destination container ran the actual Rust backend. Markdown schema/parser and package-mapping unit tests exist in source but were also blocked by the uncached Rust dependency.

## Changes made during this product pass

- Added a two-step first-run guide that displays live detected OS, architecture, and available managers and explains the read-only scan/review-first restore model. Completion is stored in the app WebView profile.
- Added local backup-history metadata for backups the user actually saved. History keeps file path/date/counts in app data; Verify rereads the referenced file and reports schema-1 legacy files as valid without an integrity digest.
- Added a capped persisted activity log and explicit Markdown export with a warning that package names or local paths may be present.
- Added a release workflow for Linux AppImage/DEB/RPM and Windows NSIS/MSI, release notes, updater payload signing, a generated Linux/Windows `latest.json`, and SHA-256 checksums. Signing secrets remain outside the repository. The workflow and manifest script have not run against a real release.
- Added Windows replace-existing semantics for atomic Markdown/log file writes and changed backup history to per-entry files so repeated history writes do not depend on Unix rename behavior.
- Preserved the existing Sculta emblem and current workspace styling. The Astra reference is used as motion/responsive inspiration; its source is a website prompt set, not a desktop UI kit.

## Distribution and platform coverage

The source contains scanner and plan code for APT, Pacman, DNF, Zypper, APK, XBPS, Portage, Nix user profiles, Slackware pkgtools inventory, WinGet, and Chocolatey. This is **implemented but not tested** on target operating systems in the current revision. No real package installation was performed. The UI does not claim an install succeeded unless backend post-install checks report success.

Alpine and musl-based environments still need a suitable musl-compatible desktop build. NixOS system/declarative packages and custom flakes require manual handling. Slackware restore depends on a matching local archive and does not verify its signature. Flatpak packaging and macOS/DMG release support are not implemented. Windows 10 and 11 installed-app behavior remains not tested; a Windows GitHub runner alone would not validate both OS versions.

## Remaining release blockers

1. Restore access to a Docker daemon and execute the requested exact-tag distro and migration matrix in isolated containers or documented VMs.
2. Provide crates.io access or a complete Rust dependency cache, then run all 44 Rust tests, `cargo check`, Clippy, and Tauri command-contract tests. Investigate and fix any compile or test failures.
3. Run frontend and dependency security checks in an environment with registry access. Add an explicit lint script if linting is intended; `package.json` currently has no lint command.
4. Configure the two updater signing secrets, run the tagged Linux/Windows release workflow, inspect every signed asset and manifest entry, and test upgrade/install behavior on target OSes.
5. Test Windows 10/11, representative Linux package installs in disposable environments, AppImage launch requirements, backup interruption/recovery, and restore cancellation.
6. Add an accessibility interaction pass and verify onboarding/history/log export in native windows. TypeScript/build checks do not establish screen-reader, focus, or visual correctness.

Configuration extraction intentionally creates Unix files with mode `0600` under a `0700` staging folder. The backup model has no source mode field, so original permissions are not preserved; this is documented in the README and remains a migration limitation.

**Readiness assessment:** the frontend build and updater-manifest fixture pass. The project is **not production-ready**: Rust has not compiled for this revision, no requested distro containers ran, native bundles were not built, CI has not run, and signed release/update behavior has not been exercised.

## Follow-up attempt after Docker Desktop was opened

| Command/check | Status | Evidence |
| --- | --- | --- |
| `docker version` | BLOCKED | Client works; server permission denied on the now-present, user-owned Desktop socket. |
| `docker info` | BLOCKED | Same socket connection failure. |
| `docker context ls` | PARTIAL | Active Desktop and default endpoints identified; neither answers the CLI. |
| `docker ps` | BLOCKED | Socket permission denied. |
| `docker run --rm hello-world` | BLOCKED | Socket permission denied before image lookup or container creation. |
| `pnpm install --frozen-lockfile` | BLOCKED | Registry DNS failures while fetching locked package tarballs. The lockfile was not edited. |
| `pnpm exec tsc --noEmit` | BLOCKED | pnpm tried to hydrate missing package links and hit the same registry DNS failures. |
| `pnpm build` | BLOCKED | pnpm tried to hydrate missing package links; registry DNS failures occurred before TypeScript/Vite could run. |
| `cargo fetch --locked` | BLOCKED | crates.io DNS failure fetching `cookie` for Tauri 2.12.7. |
| `cargo test --workspace` | BLOCKED | Same crates.io DNS failure before compilation. |
| `cargo fmt --all -- --check` | BLOCKED | Cargo rustup shim could not write `/home/kazue/.rustup/update-hashes`; direct `/usr/bin/cargo-fmt --manifest-path src-tauri/Cargo.toml --all -- --check` passes. |
| `cargo clippy --workspace --all-targets -- -D warnings` | BLOCKED | Cargo rustup shim hit the same read-only update-hash path. Direct `/usr/bin/cargo-clippy` reached dependency resolution and then failed on crates.io DNS/`cookie`. |

### Final release readiness

| Area | Status | Evidence |
| --- | --- | --- |
| Frontend | PARTIAL | TypeScript and Vite production build passed before the current install attempt. The JS chunk warning remains. The current environment no longer has `node_modules/.bin`; npm registry DNS prevents restoring links and rerunning. |
| Rust | BLOCKED | `cargo fetch`, tests, and Clippy cannot resolve the uncached `cookie` dependency. Rust format passes through the direct formatter binary. |
| Docker | BLOCKED | Desktop and default sockets both reject the sandboxed CLI; hello-world did not start. |
| Migration | NOT TESTED | No source/destination container scenario executed. |
| Security | PARTIAL | Static source changes and lockfile configuration were reviewed; dependency audits are blocked by registry DNS and no complete platform security run occurred. |
| Linux release | NOT TESTED | AppImage, DEB, and RPM workflow jobs have not run. |
| Windows release | NOT TESTED | NSIS/MSI jobs and installed-app behavior have not run on Windows. |
| Updater | BLOCKED | Manifest fixture passes, but real signatures, release secrets, and installation were not available for verification. |
| CI | NOT TESTED | Workflows parse locally but have no hosted run evidence. Release is gated on the reusable validation workflow. |

The lockfiles were preserved. No images, containers, or package installations were performed.

## Arch Linux + Hyprland follow-up

The latest Docker-free host checks and their exact outputs are in [`ARCH_HYPRLAND_TEST_REPORT.md`](ARCH_HYPRLAND_TEST_REPORT.md). Current host details: Arch Linux kernel 7.3.8, Node 24.22.1, pnpm 12.8.1, rustc/Cargo 1.100.1, GTK 3.24.52, WebKitGTK 4.1 2.54.4, AppIndicator 12.10.0, and librsvg 2.63.4. The Tauri CLI is not locally linked because pnpm cannot fetch its locked package.

The actual host Pacman database returned 152 `pacman -Qqe` package names and zero malformed lines under the application’s basic package-character rules. This does not exercise the Rust scanner. `hyprctl` IPC did not work from the command environment; no current-source Tauri binary was built or launched. Existing release artifacts are dated 2026-12-18 and predate the current 2026-12-27 sources.

The real integrity module’s standalone SHA-256 test passed again. Direct Rust formatting and Cargo manifest metadata checks passed. Full Rust, current frontend, current Tauri build, backup/restore integration, current GUI, and other-distribution tests remain blocked or not tested as listed in the Arch report. No source-level defect was proven and fixed in this follow-up; no tests were weakened.


## Final blocker-resolution follow-up

See [`ARCH_HYPRLAND_TEST_REPORT.md`](ARCH_HYPRLAND_TEST_REPORT.md) for the latest exact commands. Registry DNS still prevents frozen pnpm installation and Cargo dependency retrieval; both lockfiles remain unchanged. Direct formatting, offline manifest metadata, and the standalone integrity test passed. Current-source Tauri, backup/restore, and GUI checks remain blocked or not tested. Production and development CSPs are now separated; static assertions pass, while native enforcement is not tested. This phase used no Docker.

## Host environment validation follow-up

The user reports that host DNS and registries work. Direct requests from this Codex command process still fail resolving both `registry.npmjs.org` and `index.crates.io`; frozen pnpm install and locked Cargo fetch therefore remain BLOCKED here. The cause is scoped to this command environment, and this run cannot establish whether the host resolver works outside it. No dependencies or lockfiles changed. No Docker commands were run. See [`ARCH_HYPRLAND_TEST_REPORT.md`](ARCH_HYPRLAND_TEST_REPORT.md) for exact commands and statuses.

The latest pass also attempted `pnpm exec tsc --noEmit` and `pnpm build`; both were stopped before compilation after pnpm hit npm DNS failures. Offline Cargo test and Clippy attempts fail immediately because locked `cookie` is missing from the cache. Direct `cargo-fmt`, locked offline no-deps metadata parsing, workflow YAML parsing, and `git diff --check` passed. No current native app or backup workflow ran.


## Clippy and multiplatform build follow-up

The user-provided Clippy diagnostics were fixed without lint suppressions. The first rerun found a compile issue in the SHA block conversion and the first test run found three failures; fixes were applied and rerun. The final Rust suite passed 44/44 and Clippy passed with `-D warnings`. TypeScript and Vite production build also passed. A current Arch Tauri ELF and DEB/RPM bundles were generated; startup was blocked by sandbox `EPERM` on Wayland/X11/DBus sockets, AppImage by GitHub AppRun DNS, and Fedora/Ubuntu/Windows native runs remain untested. See `MULTIPLATFORM_BUILD_REPORT.md` and `FINAL_RELEASE_READINESS.md`.
