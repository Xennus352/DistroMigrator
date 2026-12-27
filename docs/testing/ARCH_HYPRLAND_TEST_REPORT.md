# Arch Linux + Hyprland test report

Date: 2026-12-27

## Status

This run did not use Docker. The project is **PARTIAL** for local static checks and **BLOCKED** for current-source Rust/Tauri execution because registry DNS is unavailable to this sandbox. The existing release binary is older than the source and was not treated as a current build.

## Environment

| Check | Result |
| --- | --- |
| Operating system | Arch Linux, rolling |
| Kernel | Linux 7.3.8-arch1-1, x86_64 |
| Node.js | v24.22.1 |
| pnpm | 12.8.1 |
| Rust | rustc 1.100.1 |
| Cargo | cargo 1.100.1 |
| Tauri CLI | NOT TESTED — local pnpm links are absent; `pnpm tauri --version` tried fetching the locked CLI and hit registry DNS failure |
| GTK 3 | 3.24.52 |
| WebKitGTK 4.1 | 2.54.4 |
| AppIndicator pkg-config module | `appindicator3-0.1` 12.10.0 |
| librsvg | 2.63.4 |
| Wayland environment | `WAYLAND_DISPLAY=wayland-1`, `DISPLAY=:1`, `XDG_RUNTIME_DIR=/run/user/1000`; a Wayland socket exists |
| Hyprland IPC | BLOCKED — `hyprctl version` and `hyprctl clients -j` report “Couldn't set socket timeout (2)” |

The GTK, WebKitGTK, AppIndicator, and librsvg pkg-config checks succeeded. `wayland-info` is not installed. In this command process, `WAYLAND_DISPLAY`, `HYPRLAND_INSTANCE_SIGNATURE`, and `DBUS_SESSION_BUS_ADDRESS` are absent, though `DISPLAY=:1`, `XDG_RUNTIME_DIR=/run/user/1000`, the Wayland socket, and the Hyprland sockets are visible. The shell has no `HTTP_PROXY`, `HTTPS_PROXY`, or `ALL_PROXY` configured. `getent` returned no addresses for `registry.npmjs.org` or `index.crates.io`; curl returned error 6 (“Could not resolve host”). `/etc/resolv.conf` lists NetworkManager nameservers, while route inspection fails with `Operation not permitted`, consistent with the restricted execution environment. No DNS or proxy configuration was changed.

## Commands and results

| Command | Status | Actual result |
| --- | --- | --- |
| `pnpm install --frozen-lockfile` | BLOCKED | Frozen install retried npm tarballs, including React, Vite, TypeScript, Tauri CLI, and Tailwind packages; npm hostname resolution failed. Lockfile unchanged. |
| `cargo fetch --locked` | BLOCKED | crates.io hostname resolution failed; Cargo reports `cookie` needed by `tauri v2.12.7`. |
| `pnpm exec tsc --noEmit` | BLOCKED | pnpm attempted to hydrate missing dependency links and hit npm DNS failures. |
| `pnpm build` | BLOCKED | pnpm attempted dependency hydration and hit npm DNS failures before TypeScript/Vite execution. |
| `cargo fmt --all -- --check` | BLOCKED | Cargo’s rustup shim cannot write `/home/kazue/.rustup/update-hashes` in this environment. |
| `/usr/bin/cargo-fmt fmt --manifest-path src-tauri/Cargo.toml --all -- --check` | PASS | Direct formatter check succeeded. |
| `cargo metadata --manifest-path src-tauri/Cargo.toml --offline --no-deps --format-version 1` | PASS | Manifest metadata parsed without dependency resolution. |
| `cargo test --workspace` | BLOCKED | Prior execution stopped before compilation because crates.io DNS failed fetching `cookie`. |
| `cargo clippy --workspace --all-targets -- -D warnings` | BLOCKED | Cargo shim hit the read-only rustup update-hash path; direct `cargo-clippy` then hit crates.io DNS/`cookie`. |
| `rustc --edition 2024 --test src-tauri/src/integrity.rs -o /tmp/distromigrator-integrity-test && /tmp/distromigrator-integrity-test` | PASS | Standalone test of the real integrity module: 1 SHA-256 vector test passed. |
| `pkg-config --modversion gtk+-3.0 webkit2gtk-4.1` | PASS | GTK and WebKitGTK versions above were returned. |
| `pacman -Qqe | wc -l` | PASS | 152 explicit package records read from the actual host package DB. |
| `pacman -Qqe | awk 'NF != 1 || $0 !~ /^[[:alnum:]_.+-]+$/ { bad++ } END { printf "explicit entries=%d invalid lines=%d\\n", NR, bad+0 }'` | PASS | 152 entries, 0 malformed identifier lines. This checked the Pacman output, not the Rust scanner. |
| `hyprctl version` / `hyprctl clients -j` | BLOCKED | Hyprland IPC calls could not set their socket timeout from this shell. |
| Tauri build of current source | BLOCKED | No local Tauri CLI link; pnpm dependencies and Cargo `cookie` fetch are blocked by registry DNS. |
| Current-source GUI launch, file picker, notifications, resize, shutdown/relaunch | NOT TESTED | No current-source native binary could be built or launched. |

Lockfile SHA-256 values before and after the install attempt:

- `pnpm-lock.yaml`: `ec4c0d51a348559060fb553f49b68ec79748e4b77472300c2ffcaaa6a79e965e`
- `src-tauri/Cargo.lock`: `726537f5471b54560e8fffc64a4c48dba67eb1cfc3cdbda5f98c6c50aa9e8da7`

`package.json` and both lockfiles have no changes in Git.

## Arch/Pacman assessment

`src-tauri/src/packages.rs` uses the read-only `pacman -Qqe` interface for explicitly installed packages. The host command returned 152 entries and the identifier syntax check found no malformed lines. The Rust backend did not execute against the host because the application could not compile. Therefore Pacman backend support remains **PARTIAL**, not verified.

No host packages were installed, upgraded, or removed.

## Backup and restore assessment

The existing source has tests for integrity vectors, malformed and duplicate backup content, traversal rejection, staging extraction, and activity-log replacement. The Rust suite did not compile in this environment, so those tests have no current PASS result here beyond the standalone integrity test.

Real temporary-directory backup/restore tests, actual content hashes, interrupted extraction behavior, ownership behavior, Unicode paths, symbolic-link race conditions, and native Windows replacement behavior remain **NOT TESTED**. Configuration extraction writes files as `0600` under a `0700` Unix staging directory; original source permission bits are not stored in the backup and are not preserved. An interrupted extraction leaves the `.incomplete` marker for manual recovery; there is no UI cancellation command for that extraction operation.

## Runtime artifact inspection

An existing `src-tauri/target/release/distromigrator` and older DEB/RPM artifacts are present. The binary timestamp is 2026-12-18; current Rust/frontend source timestamps are 2026-12-27. These artifacts predate this source revision, so they were not used to claim current-source build, launch, or Wayland compatibility.

## Security review

The source review confirmed package commands are passed as argument arrays, package identifiers are checked before planning, package installation requires explicit user action, and activity-log export warns that messages may contain paths or package names. Backup parsing checks size/schema/integrity and configuration extraction rejects traversal and writes to a fresh staging directory. This was a source inspection only: no current Rust suite, dependency audit, or dynamic security test could run.

No concrete injection sink or exploitable source defect was confirmed in this pass. The previous run found `app.security.csp` unset. This follow-up configures a production policy for bundled scripts, local assets, inline style attributes required by React/GSAP, and Tauri IPC. The theme bootstrap was moved to a same-origin external file so production does not need inline scripts. A separate `devCsp` permits only the Vite localhost HTTP/WebSocket endpoint. JSON/resource assertions passed, but native WebView enforcement and IPC/dialog behavior remain unverified because no current Tauri binary could be built. Runtime path races, real manager behavior, updater signatures, and dependency advisories remain unverified.

## Remaining blockers and matrix

| Area | Status |
| --- | --- |
| Frontend build | BLOCKED on current rerun; earlier build passed before dependency links disappeared |
| Rust full compile/tests/Clippy | BLOCKED by crates.io DNS and missing `cookie` cache |
| Arch package DB read | PASS for direct read-only command output; Rust scanner integration NOT TESTED |
| Hyprland IPC and current GUI runtime | BLOCKED / NOT TESTED |
| Backup/restore integration | NOT TESTED |
| Other package managers and distributions | NOT TESTED in this Arch-only run |
| Linux bundles | NOT TESTED for current source |
| Windows NSIS/MSI | NOT TESTED |
| Signed updater install | BLOCKED / NOT TESTED; real CI signing secrets and installed upgrade unavailable |
| Content Security Policy | PARTIAL — production/dev policies are configured and static assertions pass; native WebView enforcement is NOT TESTED |
| Hosted CI | NOT TESTED |

No release was published.


## Final blocker-resolution follow-up — 2026-12-27

### Environment diagnosis

| Check | Status | Evidence |
| --- | --- | --- |
| Toolchain | PASS | Node v24.22.1, pnpm 12.8.1, rustc/Cargo 1.100.1. `node`, `pnpm`, `cargo`, and `rustc` resolve to installed host paths. |
| npm registry DNS/HTTPS | BLOCKED | `getent ahosts registry.npmjs.org` returned no addresses; `curl -Iv --connect-timeout 5 https://registry.npmjs.org/` returned curl error 6. |
| crates.io DNS/HTTPS | BLOCKED | `getent ahosts index.crates.io` returned no addresses; curl returned error 6. `cargo fetch --locked` ended with `[6] Could not resolve hostname`. |
| Host versus execution boundary | PARTIAL | The command environment has restricted filesystem/network access; `/etc/resolv.conf` is readable but route inspection was denied in the prior run. Evidence establishes failure in this command environment, not whether the unrestricted host network is healthy. No DNS, proxy, or socket permissions were changed. |
| Hyprland | BLOCKED | Current process lacks `WAYLAND_DISPLAY`, `HYPRLAND_INSTANCE_SIGNATURE`, and `DBUS_SESSION_BUS_ADDRESS`; sockets are visible and owned by UID 1000. `hyprctl instances -j` exits 0 but emits only `]` (not usable JSON); `hyprctl version` times out even when given the signature parsed from the visible socket path. This does not establish an application defect. |

### Exact build attempts

| Command | Status | Actual result |
| --- | --- | --- |
| `pnpm install --frozen-lockfile` | BLOCKED | Multiple locked tarballs failed to resolve from `registry.npmjs.org`; stopped after pnpm entered long retry delay. |
| `cargo fetch --locked` (in `src-tauri/`) | BLOCKED | Exit 101: unable to fetch `cookie` for `tauri v2.12.7`; `index.crates.io` hostname resolution failed. |
| `pnpm exec tsc --noEmit` | BLOCKED | pnpm attempted to hydrate dependencies and registry DNS retries; stopped before TypeScript ran. |
| `pnpm build` | BLOCKED | Same missing dependency hydration and npm DNS failure; Vite/TypeScript did not execute. |
| `cargo fmt --all -- --check` (in `src-tauri/`) | BLOCKED | Exit 1 because Cargo attempted to create `/home/kazue/.rustup/update-hashes` on a read-only path. |
| `/usr/bin/cargo-fmt fmt --manifest-path src-tauri/Cargo.toml --all -- --check` | PASS | Direct formatter check succeeded. |
| `CARGO_NET_OFFLINE=true cargo test --workspace --locked` (in `src-tauri/`) | BLOCKED | Exit 101: locked `cookie` package is absent from the local registry cache; no project tests compiled. |
| `CARGO_NET_OFFLINE=true /usr/bin/cargo-clippy clippy --workspace --all-targets --locked -- -D warnings` | BLOCKED | Exit 101 for the same uncached `cookie` package. |
| `cargo metadata --manifest-path src-tauri/Cargo.toml --offline --no-deps --format-version 1` | PASS | Workspace/package manifest metadata parsed without dependency resolution. |
| `rustc --edition 2024 --test src-tauri/src/integrity.rs -o /tmp/distromigrator-integrity-test && /tmp/distromigrator-integrity-test` | PASS | 1 actual integrity-module SHA-256 vector passed. This is not the complete Cargo suite. |

Lockfiles remained unchanged: `pnpm-lock.yaml` SHA-256 `ec4c0d51a348559060fb553f49b68ec79748e4b77472300c2ffcaaa6a79e965e`; `src-tauri/Cargo.lock` SHA-256 `726537f5471b54560e8fffc64a4c48dba67eb1cfc3cdbda5f98c6c50aa9e8da7`.

### CSP change and verification

Production CSP now has `default-src 'self'`, `script-src 'self'`, no `unsafe-eval`, no remote script or connection origins, Tauri IPC (`ipc:` and `http://ipc.localhost`), local Tauri asset origins, and `object-src 'none'`. `style-src 'unsafe-inline'` remains because React/GSAP set per-element style attributes at runtime. The production policy does not permit Vite localhost access. `devCsp` separately allows only `http://localhost:1420` and `ws://localhost:1420` for the Vite dev server. The inline theme bootstrap was moved to `public/theme-init.js`. `node --check public/theme-init.js`, JSON parsing, and assertions for production/dev separation and no remote/unsafe-eval allowances passed. Tauri schema acceptance and actual WebView behavior are still NOT TESTED because dependencies prevent a native build.

### Current application and release verification

| Area | Status | Evidence / blocker |
| --- | --- | --- |
| Current frontend typecheck/build | BLOCKED | pnpm dependency restore cannot reach npm; previous build evidence predates current source. |
| Current Rust suite/Clippy | BLOCKED | Missing cached `cookie`; registry DNS unavailable. |
| Current Tauri build/startup | BLOCKED | Tauri CLI link absent and Cargo dependencies unavailable. |
| Backup create/verify/restore against current backend | NOT TESTED | No current backend binary/test suite could execute. |
| GUI dialogs, activity logging, shutdown/relaunch | NOT TESTED | No current Tauri window launched. |
| Active Hyprland interaction | BLOCKED | Session IPC cannot be reached from this command environment. |
| Linux/Windows release artifacts and updater signature | NOT TESTED | No current release job, platform runner, or signing secret execution. Workflow source was inspected only. |
| Docker | NOT TESTED | Deliberately not used in this phase. |

No current-source app verification can honestly be claimed. No dependency versions or lockfiles were changed, and no release was published.

## Host environment validation follow-up

The user verified the host as Arch Linux + Hyprland 0.57.2 + Wayland, Node 24.22.1, pnpm 12.8.1, Rust/Cargo 1.100.1, GTK3, and WebKitGTK 2.54.4, and reports that both registries resolve on the host. The command process here sees Arch Linux, the stated Node/pnpm/Rust versions, GTK 3.24.52, WebKitGTK 2.54.4, and Wayland session variables. Its own registry requests still fail DNS; these results are scoped to the Codex command execution environment and do not contradict the host verification.

| Command/check | Status | Actual result |
| --- | --- | --- |
| `getent ahosts registry.npmjs.org` | BLOCKED | No address returned to this command process. |
| `curl -sSI --connect-timeout 5 https://registry.npmjs.org/` | BLOCKED | curl exit 6, could not resolve host. |
| `getent ahosts index.crates.io` | BLOCKED | No address returned to this command process. |
| `curl -sSI --connect-timeout 5 https://index.crates.io/config.json` | BLOCKED | curl exit 6, could not resolve host. |
| `pnpm install --frozen-lockfile` | BLOCKED | Locked npm tarballs failed DNS; the command was stopped after pnpm scheduled a one-minute retry. No lockfile changed. |
| `cargo fetch --locked` (cwd `src-tauri`) | BLOCKED | Exit 101; `cookie` required by `tauri v2.12.7` could not be downloaded because `index.crates.io` did not resolve. |
| `node_modules/.bin/tsc` availability | BLOCKED | `node_modules/.bin` is absent; dependency installation did not complete. |
| `cargo fmt --all -- --check` (cwd `src-tauri`) | BLOCKED | Cargo shim cannot create `/home/kazue/.rustup/update-hashes` in the read-only command environment. Direct `/usr/bin/cargo-fmt` remains the successful formatter route. |
| Cargo tests / Clippy | BLOCKED | Existing evidence from this same environment shows missing cached `cookie`; no source tests were compiled in this follow-up. |
| `hyprctl --instance <socket-signature> version` | BLOCKED | The visible user-owned Hyprland socket cannot be used by this command process; `hyprctl` reports “Couldn't set socket timeout (2)”. |
| `python3` YAML parse of validation/release workflows | PASS | Both files parse; validation jobs are `checks` and `dependency_audit`; release jobs are `validation`, `linux`, `windows`, and `finalize`. This is not a hosted workflow run. |
| Linux packaging config inspection | PARTIAL | Tauri bundling is active and release args request AppImage/DEB/RPM. No current bundle was built or inspected. |
| Windows packaging config inspection | PARTIAL | Release args request NSIS/MSI. No Windows runner or installer was executed. |

The Rust binaries under `src-tauri/target` predate the current source and were not used to claim current-source tests or startup. No Docker or system package operation was performed. No release was published.

### Additional commands in this host-validation pass

| Command | Status | Actual result |
| --- | --- | --- |
| `pnpm exec tsc --noEmit` | BLOCKED | pnpm tried to hydrate the missing local installation and failed resolving locked npm tarballs; stopped before `tsc` ran. |
| `pnpm build` | BLOCKED | Dependency hydration could not complete; stopped before TypeScript/Vite ran. |
| `CARGO_NET_OFFLINE=true cargo test --workspace --locked` (cwd `src-tauri`) | BLOCKED | Exit 101: no cached `cookie` package for locked Tauri 2.12.7. |
| `CARGO_NET_OFFLINE=true /usr/bin/cargo-clippy clippy --workspace --all-targets --locked -- -D warnings` (cwd `src-tauri`) | BLOCKED | Exit 101 for the same uncached package. |
| `/usr/bin/cargo-fmt fmt --manifest-path src-tauri/Cargo.toml --all -- --check` | PASS | Direct formatter succeeded. |
| `cargo metadata --manifest-path src-tauri/Cargo.toml --locked --offline --no-deps --format-version 1` | PASS | Manifest metadata parsed; this does not compile project code. |
| `python3` PyYAML parse of both workflow files | PASS | Both GitHub Actions YAML files parsed. |
| `git diff --check` | PASS | No whitespace errors. |
| `sha256sum pnpm-lock.yaml src-tauri/Cargo.lock` | PASS | Hashes unchanged: `ec4c0d51a348559060fb553f49b68ec79748e4b77472300c2ffcaaa6a79e965e` and `726537f5471b54560e8fffc64a4c48dba67eb1cfc3cdbda5f98c6c50aa9e8da7`. |

A read-only source inspection found argument-array process invocation, manager-specific package validation, bounded backup parsing with schema-2 SHA-256 integrity checks, duplicate-package rejection, configuration traversal checks, symlink skipping during scans, and staging extraction with `create_new`. These are source findings, not dynamic security tests. No backup create/restore failure-injection scenario ran because the current Rust test suite and native build remain blocked.


## Clippy and current native-build follow-up

See `ARCH_BUILD_REPORT.md` and `MULTIPLATFORM_BUILD_REPORT.md`. The provided Clippy findings were fixed, the test suite passed 44/44, and strict Clippy passed. Native Linux Tauri build succeeded. The current binary did not launch in this tool process: AF_UNIX connection probes to Wayland/X11/DBus returned `EPERM`, and GTK init aborted. DEB/RPM were generated on Arch; AppImage download was blocked by GitHub DNS. No Docker or package installation occurred.

## User-provided host session and current rerun

The user supplied a successful host-terminal `hyprctl version` output identifying Hyprland 0.57.2 and the active instance signature. That is useful host evidence, but it was not emitted by the Codex command process. In the current command process, the same three session variables are now present, yet `hyprctl version` and `hyprctl -j clients` still time out, and direct AF_UNIX probes to Wayland, X11, and DBus return `EPERM`. The current Tauri binary consequently aborts at GTK initialization in this process. This confirms the GUI blocker is at the command sandbox boundary; no window rendering test passed.

The user also pasted an older test run showing 42 tests and three failures. The current source includes the corresponding fixes and two additional file-verification tests. A fresh run of `cargo test --workspace --locked --offline` passed **44 tests, 0 failed**; `cargo clippy --locked --offline --all-targets -- -D warnings`, `pnpm exec tsc --noEmit`, and `pnpm build` also passed again.
