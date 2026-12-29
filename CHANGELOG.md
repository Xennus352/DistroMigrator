# DistroMigrator — Version History & Dev Log

This document records every release and development update for **DistroMigrator**.
Each version starts with a **Summary Index** where short bullet items link directly via anchor tags (e.g. `[ui1]`) to the **Detailed Notes** section inside this same file.

## Table of Contents

- [v0.3.0](#v030)
- [v0.2.0](#v020)
- [v0.1.2](#v012)
- [v0.1.1](#v011)
- [v0.1.0](#v010)
- [How to Record Future Updates](#how-to-record-future-updates)

---

## v0.3.0

### Summary Index

- **All-Platform Releases & Signed Auto-Updater**
  - Added macOS Apple Silicon (`aarch64-apple-darwin`) and Intel (`x86_64-apple-darwin`) `.dmg` and signed `.app.tar.gz` updater bundles alongside Linux (`DEB`, `RPM`, `AppImage`) and Windows (`NSIS EXE`, `MSI`)
  - Updated `latest.json` updater manifest generator to cover all platforms with embedded release notes
  - Added one-command verified installers (`scripts/install.sh` for Linux/macOS and `scripts/install.ps1` for Windows)
  - Automated production release sync to `DistroMigratorPanel` upon GitHub release publication
- **Realtime DistroMigrator ↔ Panel Connection**
  - Added live SSE + fallback realtime sync (`usePanelRealtime`) connecting the desktop app directly with `DistroMigratorPanel`
  - Added live maintenance banners, announcement banners, minimum-version update prompts, and automatic update checks when a new production release is published
  - Added in-app feedback & report submission directly to `DistroMigratorPanel` Community & Admin moderation

---

## v0.2.0

### Summary Index

- **UI & Global Layout**
  - Added app version number under the sidebar logo text [`[ui1]`](#ui1)
  - Removed top-right `ready` status badge across all pages [`[ui2]`](#ui2)
  - Added global English ↔ Myanmar translation toggle button on every page [`[i18n1]`](#i18n1)
  - Added new **App versions** page with updates, packaging details, and uninstall [`[ver1]`](#ver1)
  - Cleaned up **Settings** and **Requirements** panels [`[set1]`](#set1)
- **Restore Setup & Cross-OS Resolution**
  - Upgraded Rust cross-OS package resolver (`cargo => rust`, deduplication, AUR routing, safe equivalents, exclusivity gate, local repo verification, optional Repology lookup) [`[rs1]`](#rs1)
  - Added search bar, manual manager/status filter box, and explicit selection buttons [`[rs2]`](#rs2)
  - Added color-coded status blocks (green, blue/cyan, orange) and updates-available notification banner [`[rs3]`](#rs3)
  - Added full package version tracking across export, `.md`, and import with exact-version default and latest-version switch [`[rs4]`](#rs4)
  - Persisted Restore setup state across page navigation [`[rs5]`](#rs5)
  - Moved Command Preview (`Exactly what will run`) above search & package tables with Copy button, mockup-matched 4-sided colored cards, and GSAP `ScrollTrigger` table collapsing [`[ui3]`](#ui3)
- **Production Packaging & Release Tooling**
  - Added runtime build/packaging metadata and unified version-bump scripts [`[pkg1]`](#pkg1)

### Detailed Notes

<a id="ui1"></a>
#### `[ui1]` Sidebar Version Number
- Added the live application version (`v0.1.2` / runtime Tauri version) directly beneath the `"portable setup studio"` subtitle under the **DistroMigrator** logo on the top-left sidebar across every page (`src/App.tsx`, `src/styles/studio.css`).
- [↑ Back to v0.2.0 Summary](#v020)

<a id="ui2"></a>
#### `[ui2]` Top-Right Ready Badge Removed
- Removed the `.topbar-status` (`ready` / `detecting`) pill from the top-right header bar on every page (`src/App.tsx`).
- [↑ Back to v0.2.0 Summary](#v020)

<a id="i18n1"></a>
#### `[i18n1]` Global English ↔ Myanmar Translation Toggle
- Added `src/i18n/I18nContext.tsx` with an offline Unicode Myanmar (Burmese) dictionary covering navigation, headings, buttons, filters, settings, and status labels.
- Added a top-right translate icon button (`MY` / `EN ↺`) on every page that switches the entire app to Myanmar and provides one-click undo back to English, persisted in `localStorage`.
- [↑ Back to v0.2.0 Summary](#v020)

<a id="ver1"></a>
#### `[ver1]` New App Versions Page
- Created `src/features/versions/AppVersionsView.tsx` and added **App versions** to the primary sidebar navigation.
- Moved **Application updates** (check, download, restart), **DistroMigrator dashboard / Releases & support**, and **Uninstall DistroMigrator** from Settings into the App versions page.
- Added a **Current installation** card showing installed version, detected package format (`.deb`, `AppImage`, `NSIS`, `MSI`, `macOS .app`, etc.), platform/arch, and build profile.
- [↑ Back to v0.2.0 Summary](#v020)

<a id="set1"></a>
#### `[set1]` Settings & Requirements Panel Cleanup
- Removed the **Motion** (`Animation level: Full / Calm / Off`) selector panel from `src/features/settings/SettingsView.tsx`.
- Removed the *"Install safe user-level requirements automatically on launch (WinGet and Scoop)..."* checkbox, text, and automatic launch-install behavior from `src/features/settings/RequirementsPanel.tsx` and `src/hooks/useRequirements.ts`.
- Updated Linux requirements in `src-tauri/src/requirements.rs` to check for `pkexec` (Polkit) and `curl` (optional online cross-OS Repology fallback).
- [↑ Back to v0.2.0 Summary](#v020)

<a id="rs1"></a>
#### `[rs1]` Rust Cross-OS Package Conversion & Verification Pipeline
- Rebuilt `src-tauri/src/restore.rs` with a 6-step resolution pipeline:
  1. **Normalization**: Strips architecture/version suffixes from display names (e.g. `7-Zip 19.00 (x64)` → `7-zip`, version `19.00`).
  2. **Exclusivity Gate**: Explicitly OS-exclusive drivers and proprietary single-OS apps (e.g. `DriverSetupUtility`, `Intel(R) Rapid Storage Technology`, `Adobe Acrobat XI`, `CCleaner`, `FormatFactory`, `Mavis Beacon`) are routed directly to `unavailable`.
  3. **Canonical Cross-OS Catalog**: Maps `cargo => rust` and common Windows/Linux/macOS apps across `apt`, `pacman`, `dnf`, `zypper`, `apk`, `xbps`, `flatpak`, `snap`, `winget`, and `brew`.
  4. **Local Repo Verification**: Batch-queries `apt-cache policy`, `pacman -Si`, and `dnf repoquery` offline to verify real installable package IDs and rescue unmapped slugs.
  5. **Optional Online Fallback**: Toggleable Repology API lookup with short timeout and local in-memory caching.
  6. **Strict Routing**: Any unverified or unsupported package is strictly placed in `unavailable`, preventing unselectable items from appearing inside `apt` or other manager tables.
- [↑ Back to v0.2.0 Summary](#v020)

<a id="rs2"></a>
#### `[rs2]` Restore Search, Manual Filter Box & Explicit Selection Controls
- Replaced the two unlabeled checkmark icons in the Package mapping header with explicit, labeled buttons: **Select all installable**, **Select visible**, **Select updates**, **Unselect visible**, and **Unselect all**.
- Added a live search bar (matching original name, mapped name, manager, or version) and a manual **Filters** box with checkboxes for package managers (`apt`, `pacman`, `unavailable`, etc.) and statuses (`Not installed`, `Installed (latest)`, `Update available`, `Converted (cross-OS)`, `Unavailable`, `Selected only`).
- [↑ Back to v0.2.0 Summary](#v020)

<a id="rs3"></a>
#### `[rs3]` Color-Coded Package Blocks & Update Notification Banner
- Added an **Updates available** banner with the total count of updatable packages above the summary row on the Restore page, with quick **Filter updates** and **Select updates** actions.
- Highlighted package blocks by state:
  - **Green**: Already installed and on the latest version.
  - **Blue / Cyan**: Installed exact version, with a newer version available (selectable to update).
  - **Orange**: Unavailable on this OS or not installed with a newer version available.
- [↑ Back to v0.2.0 Summary](#v020)

<a id="rs4"></a>
#### `[rs4]` Full Package Versions & Exact vs. Latest Install Mode
- Updated `src-tauri/src/packages.rs` and `src-tauri/src/markdown.rs` so exports and Markdown backups record full version details across `apt`, `pacman`, `dnf`, `flatpak`, `snap`, `brew`, `winget`, and `choco`.
- Latest available versions are captured during **import** (never during export).
- Defaults to installing the **exact imported version** (`apt pkg=ver`, `dnf pkg-ver`, `winget --version`, `cargo --version`, `npm pkg@ver`, etc.) with both a global mode switch and per-package `Exact` / `Latest` toggles.
- [↑ Back to v0.2.0 Summary](#v020)

<a id="rs5"></a>
#### `[rs5]` Restore State Persistence Across Page Navigation
- Created `src/features/markdown-importer/RestoreContext.tsx` and wrapped the app in `RestoreStateProvider` (`src/main.tsx`) so switching between Overview, Create backup, Restore setup, App versions, and Settings preserves the imported `.md` document, selected packages, filters, and version preferences.
- [↑ Back to v0.2.0 Summary](#v020)

<a id="ui3"></a>
#### `[ui3]` Command Preview Copy Button & GSAP ScrollTrigger Table Collapsing
- Added a **Copy** button (`Copy` / `Copied`) to the `Exactly what will run` Command Preview card.
- Added GSAP `ScrollTrigger` velocity detection on `.app-content-scroll` so fast downward scrolls compact large package tables (`apt`, `pacman`, `unavailable`, etc.) to `viewport rows + 6`, showing an inner bottom fade shadow with **Show more**, **Show all**, and **Collapse** buttons.
- [↑ Back to v0.2.0 Summary](#v020)

<a id="pkg1"></a>
#### `[pkg1]` App Version & Packaging Production Logic
- Added `get_app_build_info` Tauri command (`src-tauri/src/lib.rs`) returning runtime version, package format, target OS/arch, build profile, and platform uninstall info.
- Added `scripts/bump-version.mjs` and `pnpm version:bump <X.Y.Z>` / `pnpm package:build` scripts in `package.json` to keep `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml` synchronized.
- [↑ Back to v0.2.0 Summary](#v020)

---

## v0.1.2

### Summary Index

- Fixed Linux package metadata and desktop entry validation [`[v012-1]`](#v012-1)
- Skipped already-installed apps during restore dry-run [`[v012-2]`](#v012-2)

### Detailed Notes

<a id="v012-1"></a>
#### `[v012-1]` Linux Package Metadata & Desktop Validation
- Updated Linux packaging metadata (`src-tauri/linux/com.itlens.distromigrator.metainfo.xml`, `DistroMigrator.desktop.hbs`) and automated checks (`scripts/check-linux-package.py`).
- [↑ Back to v0.1.2 Summary](#v012)

<a id="v012-2"></a>
#### `[v012-2]` Installed App Detection During Restore
- Added host installed-package scanning during restore preview so already-installed packages are detected and marked before running package manager commands.
- [↑ Back to v0.1.2 Summary](#v012)

---

## v0.1.1

### Summary Index

- Fixed release audit dependencies and prepared v0.1.1 build pipeline [`[v011-1]`](#v011-1)

### Detailed Notes

<a id="v011-1"></a>
#### `[v011-1]` Release Audit & Dependency Fixes
- Resolved dependency audit issues and synchronized version manifests for the `v0.1.1` Windows and Linux release artifacts.
- [↑ Back to v0.1.1 Summary](#v011)

---

## v0.1.0

### Summary Index

- Initial multi-platform release of DistroMigrator desktop app [`[v010-1]`](#v010-1)
- Signed updater pipeline and GitHub Releases workflow [`[v010-2]`](#v010-2)

### Detailed Notes

<a id="v010-1"></a>
#### `[v010-1]` Initial Desktop Release
- Launched the Tauri + React desktop studio with OS/distro detection, read-only package & dotfile scanning, schema v2 SHA-256 Markdown backup export, dry-run restore preview, and direct package manager execution without shell interpolation.
- [↑ Back to v0.1.0 Summary](#v010)

<a id="v010-2"></a>
#### `[v010-2]` Signed Updater & Release Infrastructure
- Configured Tauri updater signing keys, `scripts/release-all.sh`, `scripts/generate-updater-manifest.mjs`, and dashboard integration for Windows (`.exe`, `.msi`) and Linux (`.deb`, `.rpm`, `.AppImage`) releases.
- [↑ Back to v0.1.0 Summary](#v010)

---

## How to Record Future Updates

1. Add a new version section (`## vX.Y.Z — YYYY-MM-DD`) at the top (or promote `## Unreleased` when tagging a release with `pnpm version:bump X.Y.Z`).
2. List concise bullets under **Summary Index** with unique anchor tags like `[ui1]`, `[fix1]`, `[rs1]`, linked as `` [`[ui1]`](#ui1) ``.
3. Add the matching `<a id="ui1"></a>` heading under **Detailed Notes** with full technical context and affected files.
