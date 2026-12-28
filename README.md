# DistroMigrator

DistroMigrator is a desktop app for inventorying software and configuration files, exporting a portable Markdown backup, and reviewing package installation plans on another machine.

Built with **Tauri v2**, **React**, **TypeScript**, **Tailwind CSS v4**, and **GSAP**.

## Highlights

- Detects Windows, Arch Linux, BlackArch, Debian, Ubuntu, Kali Linux, Parrot OS, Fedora, and other Linux distributions through `/etc/os-release`.
- Detects package managers including WinGet, Chocolatey, APT/dpkg, DNF, Zypper, apk, Pacman, yay/paru, XBPS, Portage, Nix, Slackware pkgtools, Flatpak, Snap, and Homebrew.
- Inventories versioned runtimes and tools including Git, Node.js, npm, pnpm, Bun, Deno, Python, pipx, uv, Cargo, Rust, Go, Java, .NET, Docker, Podman, kubectl, Terraform, and VS Code.
- Scans explicit package selections where the manager exposes them (`apt-mark showmanual`, `pacman -Qqe`, DNF user-installed queries, Nix user profiles, and Windows managers). Slackware's package database is an installed inventory, not an explicit-selection list.
- Exports human-readable Markdown with versioned JSON blocks for reliable re-import.
- Suggests a small set of cross-platform name mappings for review; mapped items start unselected.
- Previews every package-manager command before it runs.
- Streams installation progress into a Dynamic Island notification.
- Checks GitHub Releases for signed application updates.
- Shows a first-launch compatibility guide and remembers completed onboarding.
- Keeps metadata for saved backups, with on-demand integrity verification.
- Exports recent operation activity as a reviewable Markdown log.
- Uses a responsive workspace with restrained page transitions and reduced-motion support.

## Prerequisites

### All platforms

- Node.js 20 or newer
- pnpm 9 or newer
- Rust (stable) and Cargo, installed through [rustup](https://rustup.rs/)
- Tauri v2 platform prerequisites for your operating system

### Linux

Tauri v2 needs WebKitGTK and a few build tools.

**Arch Linux / BlackArch**

```bash
sudo pacman -S --needed \
  base-devel curl wget file openssl \
  webkit2gtk-4.1 libayatana-appindicator librsvg patchelf
```

**Debian / Ubuntu / Kali / Parrot**

```bash
sudo apt update
sudo apt install -y \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev \
  build-essential curl wget file libssl-dev
```

**Fedora**

```bash
sudo dnf install -y \
  webkit2gtk4.1-devel libappindicator-gtk3-devel librsvg2-devel \
  gcc-c++ make openssl-devel pkgconf-pkg-config
```

### Windows

1. Install the [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**.
2. Install the current [WebView2 runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if it is not already present.
3. Install Rust using `rustup` with the default `stable-msvc` toolchain.
4. Install Node.js and pnpm.

## Development

```bash
pnpm install
pnpm tauri dev
```

The Tauri command starts Vite on `http://localhost:1420` and opens the native desktop window.

To inspect only the React interface in a browser:

```bash
pnpm dev
```

Browser mode uses sample system data because Tauri IPC is unavailable. It can export and inspect a Markdown backup, but package installation requires `pnpm tauri dev` or a packaged build.

## Production builds

```bash
pnpm tauri build
```

- Linux: `.deb`, `.rpm`, and/or AppImage output under `src-tauri/target/release/bundle/`
- Windows: `.msi` and `.exe` installer output under `src-tauri/target/release/bundle/`

The manually dispatched `Build and publish desktop release` workflow takes an
existing `vX.Y.Z` tag and uses native Linux and Windows runners in
[`release.yml`](.github/workflows/release.yml). The workflow produces AppImage,
DEB, RPM, NSIS, and MSI artifacts, signed Tauri updater payloads, a
`latest.json` manifest for Linux AppImage and Windows NSIS, and
`CHECKSUMS.txt`. Configure `TAURI_SIGNING_PRIVATE_KEY` before dispatching the
workflow and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` if the key is encrypted.
Keep the private signing key outside Git. Release
automation is configured but remains unverified until the workflow
finishes and the installers and updater are tested on target systems. Flatpak
and macOS/DMG are not release targets.

The companion DistroMigrator Panel serves installation guides and verified
downloads. Its bundled Linux DEB/RPM files are unsigned development artifacts;
the Panel's release API adds Windows and Linux installers only after a GitHub
release is published with SHA-256 digests or `CHECKSUMS.txt`. See
[`RELEASING.md`](RELEASING.md) for the publication and verification steps.

Settings reads the Panel's public `/api/desktop` endpoint for the latest
published release, the number of managed downloads, and a short message that
the Panel administrator can edit in `/portal` under page `desktop`. Settings
also opens the Panel's releases, guides, and community pages in the system
browser. The Appwrite API key stays on the Panel server. The desktop app does
not send backups, inventory, or activity logs to the Panel. Installation still
uses the signed Tauri updater manifest from GitHub Releases.

The active bundle targets can be narrowed in `src-tauri/tauri.conf.json`.

Linux DEB and RPM packages include the desktop launcher, 512px application icon,
AppStream metadata, publisher, homepage and Apache-2.0 license. Package hooks
refresh the desktop and icon caches. App Center metadata for an older installed
package updates after installing a newly built package.

Importing a backup scans the destination inventory and marks applications that
are already installed. Those entries are skipped in the installation plan.
Use **Check installed apps** to refresh after making changes outside the app.
Successful and partially successful restores mark each verified package as
installed. An unavailable inventory check is shown as unverified rather than
claiming that the application is missing.

### Uninstall on Windows

Open **Settings → Uninstall DistroMigrator**, then confirm. The app closes and opens its Windows uninstaller. Both EXE/NSIS installations and MSI installations are supported. Administrator approval may be requested by Windows. Exported backups and applications installed through migration are kept.

If this copy's uninstall files or registration are missing, Settings shows repair instructions and keeps the app open. Reinstall into the same folder, then retry uninstall. The action is available in installed Windows release builds; Linux copies are removed through their system package manager.

### Installed-app runtime requirements

Installers use the platform's normal dependency mechanism so the runtime is present before the app launches:

- **Windows NSIS/MSI:** the installer checks for Microsoft Edge WebView2 Runtime and silently runs Tauri's embedded WebView2 bootstrapper if it is missing. The bootstrapper downloads the current runtime, so an internet connection is required when WebView2 is not already installed. `WebView2Loader.dll` is bundled beside the application executable.
- **Windows launch:** install with the generated NSIS setup or MSI. Do not copy or run `distromigrator.exe` by itself; `WebView2Loader.dll` must stay beside it. An installed-app launch test on Windows remains required before announcing a release.
- **Debian packages:** APT installs `libwebkit2gtk-4.1-0` and `libgtk-3-0` from the configured repositories.
- **RPM packages:** DNF/Zypper resolve the WebKitGTK 4.1 and GTK 3 shared-library capabilities declared by the package.
- **Arch Linux:** use the AppImage, which carries its application dependencies rather than installing them through Pacman.
- **AppImage:** the AppImage bundle carries its application dependencies; the host still needs a compatible glibc and AppImage support.
- **macOS:** WebKit is supplied by macOS, so the app has no separate WebView runtime installer.

Package-managed Linux installation requires enabled repositories and network access if those libraries are absent. The installer does not run arbitrary `apt`, `dnf`, `zypper`, or `pacman` commands itself; the package manager resolves declared dependencies as part of the normal install.

## Compatibility and cross-OS restore

- Windows 10/11 x64 is the intended Windows target. Package-manager scanning uses WinGet and optional Chocolatey. WinGet requires Windows 10 version 1809 or newer. The installer provisions WebView2 when needed.
- WinGet export has a three-minute bound for first-run source initialization. Windows uninstall registry entries are also scanned as inventory. Registry display names have no verified install IDs and are disabled in the restore preview.
- Native scans and installation plans are implemented for the APT, Pacman, DNF, Zypper, APK, XBPS, and Portage families. NixOS user profiles are scanned and can be planned through `nix profile install` for simple nixpkgs attributes. Slackware's pkgtools database is scanned as inventory only. Availability of a scanner does not mean a distributed binary runs on every version or architecture of that OS.
- NixOS system packages, custom flakes, and declarative configuration need manual review. DistroMigrator never edits `/etc/nixos`, runs `nixos-rebuild`, or assumes that a system package belongs in a user profile. Slackware inventory items are enabled only when a matching local package archive is present in the known cache folders. Generic Linux builds require compatible GTK/WebKitGTK and libc libraries; Alpine and musl-based Void installations require musl-compatible builds.
- The same Markdown file can be imported on Windows and Linux. Known native-package aliases are suggested but unselected; unknown Windows/Linux names cannot be installed automatically. Linux-to-Windows mappings target WinGet only. Repository availability and final installed state are checked by the target manager.
- Markdown is an inventory and selected configuration backup, not a portable copy of application binaries. Software must exist for the target OS. Configuration files can be extracted into a newly created staging folder for review; applying them remains manual because paths and formats differ between OSes.
- Startup detection is silent. Each user operation rings on completion rather than both start and finish. Automatic requirement installation is opt-in in Settings.

### Compatibility status

1. **Implemented and tested:** standalone SHA-256 vectors and frontend type/build checks on this Arch development host. The new Rust package/backup tests have not run because Cargo cannot resolve an uncached Tauri dependency here.
2. **Implemented but unverified:** Ubuntu, Debian, Mint, Pop!_OS (APT); Arch, Manjaro, EndeavourOS (Pacman); Fedora, RHEL, Rocky, AlmaLinux (DNF); openSUSE (Zypper); Alpine (APK); Void (XBPS); Gentoo (Portage); NixOS simple user profiles; Windows 10/11 WinGet and optional Chocolatey. Runtime installation and packaging on these systems require target-host tests.
3. **Not implemented:** NixOS declarative/system and custom-flake restore; Slackware archive download, repository resolution, and restore when no matching local archive exists; Scoop scanning and installation; automatic application of configuration files.

Desktop release compatibility is tracked separately from package-manager support:

- **Implemented and tested:** the first-run UI and activity-log export build and pass TypeScript validation; a native release is not tested.
- **Implemented but unverified:** Linux AppImage/DEB/RPM and Windows NSIS/MSI build jobs are configured in `.github/workflows/release.yml`; signed updater artifacts and a Linux/Windows manifest are generated when release secrets are configured.
- **Not implemented:** Flatpak packaging and macOS/DMG release support. The existing macOS-specific source is not covered by a macOS build or installed-app test.

| System | Native scan | Install plan | Execution status |
| --- | --- | --- | --- |
| Ubuntu, Debian, Mint, Pop!_OS | APT manual list | APT | Implemented but unverified on target hosts |
| Arch, Manjaro, EndeavourOS | Pacman explicit list | Pacman | Implemented but unverified in this revision |
| Fedora, RHEL, Rocky, AlmaLinux | DNF user-installed list | DNF | Implemented but unverified |
| openSUSE | Zypper installed explicit list | Zypper | Implemented but unverified |
| Alpine | APK world file | APK | Implemented but unverified; musl build needed |
| Void | XBPS manual list | XBPS | Implemented but unverified |
| Gentoo | Portage world file | Portage atoms | Implemented but unverified |
| NixOS | nixpkgs user profile entries | Nix user profile only | Implemented but unverified; system config manual |
| Slackware | pkgtools database | `installpkg` for matching local archives in configured cache folders | Implemented but unverified; archives are not downloaded or guessed |
| Windows 10/11 | WinGet, Chocolatey; registry fallback inventory | WinGet, Chocolatey | Implemented but unverified on Windows 10/11 |

Desktop application installers are scoped to Linux AppImage/DEB/RPM and Windows NSIS/MSI by the release workflow. Flatpak and macOS/DMG remain unimplemented release targets. Configured workflows are unverified until they complete on hosted runners.

Scoop batch shims are not executed or scanned. Chocolatey installs require DistroMigrator to run as Administrator. Registry fallback names are inventory only. A Windows 11 GitHub runner cannot substitute for Windows 10/11 installed-app testing.

References: [WinGet installation requirements](https://learn.microsoft.com/windows/package-manager/winget/), [WinGet export](https://learn.microsoft.com/windows/package-manager/winget/export), and [Tauri platform dependencies](https://tauri.app/start/prerequisites/).

## Architecture

```text
src/
├── features/
│   ├── dashboard/              # Migration overview
│   ├── dynamic-island/         # Shared notification and progress state
│   ├── installer/              # Shared install runner and event stream
│   ├── liquid-edges/           # Organic SVG panel edges and ambient blobs
│   ├── markdown-importer/      # Import, mapping, dry-run, and restore UI
│   ├── os-detector/            # Detected platform presentation
│   ├── scanner-exporter/       # Package/config inventory and Markdown export
│   └── settings/               # Diagnostics and safety model
├── lib/tauri.ts                # Typed IPC facade and browser preview adapter
└── types.ts                    # Shared TypeScript IPC models

src-tauri/src/
├── installer.rs                # Validated, shell-free package execution
├── config_restore.rs           # Explicit safe extraction to a staging folder
├── integrity.rs                # SHA-256 backup digest
├── markdown.rs                 # Markdown generation and strict parsing
├── models.rs                   # Serde models shared over IPC
├── packages.rs                 # Explicit package and selected-file scanning
├── restore.rs                  # Package-name mapping and restore warnings
├── system.rs                   # OS/distro, manager, and runtime detection
└── updates.rs                  # Signed update lifecycle
```

Rust commands are asynchronous at the Tauri boundary. Package scans run in worker tasks, installation output is emitted as `install-progress` events, and package arguments are validated before they are passed directly to a package manager.

## Backup format

An export is a regular `.md` file with readable sections, four inventory blocks, and an integrity block:

```markdown
<!-- distro-migrator:metadata
{ ...source system and schema metadata... }
-->

<!-- distro-migrator:packages
{ ...package groups... }
-->

<!-- distro-migrator:tools
{ ...detected tool versions... }
-->

<!-- distro-migrator:dotfiles
{ ...selected configuration contents... }
-->

<!-- distro-migrator:integrity
"...SHA-256 hex digest..."
-->
```

Schema 2 backups include a SHA-256 digest over the four JSON payloads. Editing a payload requires creating a new backup; a digest checks accidental or malicious changes, not the identity of the sender. Legacy schema 1 files still import without an integrity guarantee. The human-readable sections remain editable and are not used for restore.

## Safety and limits

- Detection and scanning commands are read-only.
- A small allowlist of configuration files for detected tools is scanned automatically; users can select additional files or folders.
- Symbolic links, `.git`, `node_modules`, `target`, `.cache`, and `__pycache__` directories are skipped.
- Configuration files larger than 2 MB are omitted; a backup import is limited to 16 MB. Import rejects duplicate package records, invalid encodings or sizes, and unsafe relative paths. Configuration entries are never extracted automatically.
- Package names are checked before execution and commands are never interpolated into a shell.
- On Linux, privileged APT/DNF/Pacman/Zypper/apk operations use `pkexec` to show the host authentication prompt. If Polkit is unavailable, installation stops with a clear error.
- Slackware `installpkg` runs through `pkexec` and uses only a unique matching `.tgz`, `.txz`, `.tbz`, or `.tlz` file already found in `/var/cache/packages`, `/var/cache/slackpkg/packages`, or `$HOME/.cache/distromigrator/slackware-packages`. DistroMigrator does not verify the archive signature; review its source and integrity before selecting it.
- AUR helpers, Snap, Flatpak, and Homebrew may require the user to authorize their own sandbox or repository behavior.
- Existing installations are not removed. Restores only install selected items.
- A backend-wide installation coordinator prevents overlapping package and requirement installs. The UI offers cancellation; a terminated manager may still leave some packages installed, and verified partial results are reported.
- Configuration file contents are included in backups. Explicit extraction creates a new folder without overwriting existing files; an `.incomplete` marker remains if extraction stops early. Apply the extracted files manually after reviewing them.
- Configuration backup records do not contain source permission bits. Extracted files are owner-only on Unix (`0600`) inside an owner-only staging folder (`0700`); adjust permissions manually after review if needed.

## Validation

```bash
pnpm build
cd src-tauri
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets
cargo test --locked
cd ..
pnpm audit --audit-level high
cargo audit --file src-tauri/Cargo.lock
```

These commands require a working package registry and installed Tauri platform prerequisites. Use representative target hosts for native scan, install, cancel, and packaging tests before releasing.
