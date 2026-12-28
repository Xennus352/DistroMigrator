# Releasing DistroMigrator

The desktop app checks the latest published release of `Xennus352/DistroMigrator` for updater packages signed by the key in `src-tauri/tauri.conf.json`. The companion DistroMigrator Panel reads that release for download links and accepts only assets with SHA-256 digests or entries in `CHECKSUMS.txt`.

## Before a release

After committing the app changes and workflow files, run from the repository:

```bash
bash scripts/release-all.sh
```

For the initial release, the dedicated private key is stored locally at `.release-keys/distromigrator.key` with restricted file permissions and is ignored by Git. Back it up securely. `bash scripts/finish-release.sh` uploads this key through the GitHub CLI, configures the empty key password, tests and pushes the sibling Panel repository, then runs the desktop release launcher. It requires access to both repositories. Never commit the private key.

The script checks matching versions in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`, verifies GitHub CLI login and the updater signing secret, pushes the current branch and a new version tag, then dispatches the release workflow. Existing tags are rejected. If dispatch fails after the tag was pushed, retry with `gh workflow run release.yml --ref vX.Y.Z -f tag=vX.Y.Z`.

Outputs target x64 Windows (EXE/MSI) and x64 Linux (DEB/RPM/AppImage). Debian/Ubuntu families use DEB, Fedora/openSUSE families use RPM, and compatible other Linux distributions can use AppImage. These packages still need testing on the intended hosts. ARM, 32-bit, macOS, Android and iOS are not built by this workflow. Tauri updater artifacts use the signed AppImage and NSIS EXE directly.

1. Run `pnpm install --frozen-lockfile`, `pnpm build`, and the validation commands in `README.md`. Resolve CI failures on both Linux and Windows. The native build jobs must produce AppImage, DEB, RPM, NSIS EXE and MSI packages.
2. Keep the updater private key in secure storage outside Git. Set its full contents as the Actions secret `TAURI_SIGNING_PRIVATE_KEY`. Set `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` only if the key is encrypted. A lost private key means existing installations cannot verify future automatic updates with the configured public key.
3. Set the same version in `package.json` and `src-tauri/tauri.conf.json`, commit it, and push a matching `vX.Y.Z` tag.
4. In GitHub Actions, manually run **Build and publish desktop release** with that existing tag. Pushing the tag alone does not start this workflow. The workflow validates the code, builds on native Linux and Windows runners, uploads the installers and signed updater payloads to a draft release, creates `latest.json` and `CHECKSUMS.txt`, then publishes the release.

The release job has not been verified end to end in this workspace. Do not treat a passing compile as an installed-app test.

The `v0.1.0` attempt passed native validation on Windows and Linux but failed its dependency audit before packaging. The next version is `v0.1.1`: its lockfile updates `serde_json` to 1.0.157 and removes the opener plugin's `zbus` dependency. Dashboard links use a native command restricted to the three known support pages. Run `bash scripts/release-all.sh` to start the new version after pushing these changes. The audit and native tests remain required in CI.

## Verify publication

1. Check that the published release contains nonempty AppImage, DEB, RPM, NSIS EXE, MSI, signed updater files, `latest.json`, and `CHECKSUMS.txt`.
2. Download each installer and compare its SHA-256 hash with `CHECKSUMS.txt`. Install and launch the appropriate package on representative Windows, Debian/Ubuntu, Fedora/openSUSE and AppImage hosts. Exercise scanning, backup export/import and uninstall.
3. On an installed copy of the previous version, check for an update, download it and restart. Confirm the installed version changed on both Linux and Windows.
4. Open the Panel's `/downloads` page. Confirm that the newly published installers appear with the correct version, sizes and hashes and that every link downloads the expected file.

The Panel also bundles older, unsigned Linux development packages. Replace or remove them when a verified public release supersedes them. Flatpak and macOS packages are outside the current release scope.
