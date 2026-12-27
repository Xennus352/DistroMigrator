# DistroMigrator

DistroMigrator is a desktop app for inventorying software and configuration files, exporting a portable Markdown backup, and reviewing package installation plans on another machine.

Built with **Tauri v2**, **React**, **TypeScript**, **Tailwind CSS v4**, and **GSAP**.

## Highlights

- Detects Windows, Arch Linux, BlackArch, Debian, Ubuntu, Kali Linux, Parrot OS, Fedora, and other Linux distributions through `/etc/os-release`.
- Detects package managers including WinGet, Scoop, Chocolatey, APT/dpkg, DNF, Zypper, apk, Pacman, yay/paru, XBPS, Portage, Flatpak, Snap, and Homebrew.
- Inventories versioned runtimes and tools including Git, Node.js, npm, pnpm, Bun, Deno, Python, pipx, uv, Cargo, Rust, Go, Java, .NET, Docker, Podman, kubectl, Terraform, and VS Code.
- Scans only explicitly installed packages by default (`apt-mark showmanual`, `pacman -Qqe`, DNF user-installed queries, and the equivalent Windows managers).
- Exports human-readable Markdown with versioned JSON blocks for reliable re-import.
- Maps package names between Debian, Arch, Fedora, and Windows targets before installation.
- Previews every package-manager command before it runs.
- Streams installation progress into a Dynamic Island notification.
- Checks GitHub Releases for signed application updates.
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

The active bundle targets can be narrowed in `src-tauri/tauri.conf.json`.

### Uninstall on Windows

Open **Settings → Uninstall DistroMigrator**, then confirm. The app closes and opens its Windows uninstaller. Both EXE/NSIS installations and MSI installations are supported. Administrator approval may be requested by Windows. Exported backups and applications installed through migration are kept.

If this copy's uninstall files or registration are missing, Settings shows repair instructions and keeps the app open. Reinstall into the same folder, then retry uninstall. The action is available in installed Windows release builds; Linux copies are removed through their system package manager.

### Installed-app runtime requirements

Installers use the platform's normal dependency mechanism so the runtime is present before the app launches:

- **Windows NSIS/MSI:** the installer checks for Microsoft Edge WebView2 Runtime and silently runs Tauri's embedded WebView2 bootstrapper if it is missing. The bootstrapper downloads the current runtime, so an internet connection is required when WebView2 is not already installed. `WebView2Loader.dll` is bundled beside the application executable.
- **Windows launch:** install with the generated NSIS setup or MSI. Do not copy or run `distromigrator.exe` by itself; `WebView2Loader.dll` must stay beside it. CI installs the NSIS package and checks both files before launching the installed app.
- **Debian packages:** APT installs `libwebkit2gtk-4.1-0` and `libgtk-3-0` from the configured repositories.
- **RPM packages:** DNF/Zypper resolve the WebKitGTK 4.1 and GTK 3 shared-library capabilities declared by the package.
- **Arch Linux:** use the AppImage, which carries its application dependencies rather than installing them through Pacman.
- **AppImage:** the AppImage bundle carries its application dependencies; the host still needs a compatible glibc and AppImage support.
- **macOS:** WebKit is supplied by macOS, so the app has no separate WebView runtime installer.

Package-managed Linux installation requires enabled repositories and network access if those libraries are absent. The installer does not run arbitrary `apt`, `dnf`, `zypper`, or `pacman` commands itself; the package manager resolves declared dependencies as part of the normal install.

## Compatibility and cross-OS restore

- Windows 10/11 x64 is the intended Windows target. Package-manager scanning needs WinGet, Scoop, or Chocolatey. WinGet requires Windows 10 version 1809 or newer. The installer provisions WebView2 when needed.
- WinGet export has a three-minute bound for first-run source initialization. If all Windows manager scans yield no packages, a local registry inventory is exported instead. Inventory names have no verified install IDs and are disabled in the restore preview.
- System scans and install plans cover Debian/Ubuntu/Kali/Parrot/Mint (APT), Arch/Manjaro/EndeavourOS (Pacman), Fedora/RHEL/Rocky/AlmaLinux (DNF), openSUSE (Zypper), Alpine (apk), Void (XBPS), and Gentoo (Portage). Gentoo restores native package atoms only onto Gentoo; custom Portage sets are skipped. Availability of a scanner does not mean a distributed binary runs on every version or architecture of that OS.
- Other Linux families, including NixOS and Slackware, do not yet have native package scanners/installers. Available Flatpak, Snap and Homebrew stores can still be scanned. Generic Linux builds require compatible GTK/WebKitGTK and libc libraries; Alpine and musl-based Void installations require musl-compatible builds.
- The same Markdown file can be imported on Windows and Linux. Known native-package aliases are translated, and unknown Windows/Linux names are left unselected for review. Linux-to-Windows mappings target WinGet only; WinGet IDs are never sent to Scoop or Chocolatey. Repository availability is checked by the actual manager at install time.
- Markdown is an inventory and selected configuration backup, not a portable copy of application binaries. Software must exist for the target OS. Configuration contents are preserved but applied manually, since paths and formats can differ between OSes.
- Startup detection is silent. Each user operation rings on completion rather than both start and finish. Automatic requirement installation is opt-in in Settings.

The Windows fixes and broad distro coverage must be validated on real Windows 10/11 installations and representative Linux systems before claiming universal support. CI on `windows-latest` is not a Windows 10 desktop test.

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
├── markdown.rs                 # Markdown generation and strict parsing
├── models.rs                   # Serde models shared over IPC
├── packages.rs                 # Explicit package and selected-file scanning
├── restore.rs                  # Package-name mapping and restore warnings
├── system.rs                   # OS/distro, manager, and runtime detection
└── updates.rs                  # Signed update lifecycle
```

Rust commands are asynchronous at the Tauri boundary. Package scans run in worker tasks, installation output is emitted as `install-progress` events, and package arguments are validated before they are passed directly to a package manager.

## Backup format

An export is a regular `.md` file with readable sections and four machine-readable blocks:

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
```

The blocks are the restore source of truth. They can be edited by hand as long as the marker comments and valid JSON remain intact. The human-readable sections make the file easy to audit or reuse outside DistroMigrator.

## Safety and limits

- Detection and scanning commands are read-only.
- A small allowlist of configuration files for detected tools is scanned automatically; users can select additional files or folders.
- Symbolic links, `.git`, `node_modules`, `target`, `.cache`, and `__pycache__` directories are skipped.
- Configuration files larger than 2 MB are omitted; a backup import is limited to 16 MB.
- Package names are checked before execution and commands are never interpolated into a shell.
- On Linux, privileged APT/DNF/Pacman/Zypper/apk operations use `pkexec` to show the host authentication prompt. If Polkit is unavailable, installation stops with a clear error.
- AUR helpers, Snap, Flatpak, and Homebrew may require the user to authorize their own sandbox or repository behavior.
- Existing installations are not removed. Restores only install selected items.
- System package scanning supports Arch, Debian, Fedora, openSUSE, and Alpine families. On other Linux families, the app reports that the system manager is unsupported and still scans available cross-distro stores.
- Configuration file contents are included in backups, but the current restore flow installs packages only. Apply configuration files manually after reviewing them.

## Validation

```bash
pnpm build
cd src-tauri && cargo check
```
