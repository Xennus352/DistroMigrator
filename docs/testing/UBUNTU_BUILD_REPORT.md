# Ubuntu build report

Date: 2026-12-27

## Status

**NOT TESTED on Ubuntu.** The only available build host is Arch Linux. Current-source DEB generation succeeded on Arch, but that does not establish an Ubuntu-native build or runtime result. No Ubuntu package was installed.

The manual platform workflow now defines an `ubuntu-22.04` job for AppImage and DEB, with frozen pnpm install, TypeScript/build checks, native Tauri bundling, and artifact existence checks. It has not run in GitHub Actions.

## Local evidence

The Arch-generated DEB was recognized as Debian binary package format 2.0; its control metadata and payload paths were inspected. It declares `libwebkit2gtk-4.1-0` and `libgtk-3-0`. Ubuntu installation, file dialogs, APT detection, backup/restore paths, package install/remove, and application startup remain **NOT TESTED**.

AppImage generation on Arch was **BLOCKED** because AppRun could not be downloaded from GitHub due DNS failure inside the Codex command environment.
