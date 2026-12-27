# Releasing DistroMigrator

Updates are served from the latest published GitHub release of
`Xennus352/DistroMigrator`. The app accepts only updates signed with the public
key in `src-tauri/tauri.conf.json`.

1. Save the generated private key from `/tmp/distromigrator-updater.key` in a
   secure, durable location. Keep it out of the repository. Add its **full
   contents** as the repository Actions secret `TAURI_SIGNING_PRIVATE_KEY`.
   The generated key has an empty password, so no password secret is needed.
2. Set the next version in `src-tauri/tauri.conf.json` and `package.json`.
   Commit and push the changes, then push a matching `vX.Y.Z` tag.
3. The release workflow builds and signs Windows and Linux artifacts,
   uploads `latest.json`, and creates a draft GitHub release. Review the
   assets, then publish the draft to make the update available to installed
   apps.
4. Test an installed copy of the previous version: open Settings, check for
   updates, download the new version, and select **Restart now**. Confirm that
   Settings shows the new installed version after restart.

The local sandbox cannot fetch AppImage packaging tools or access a graphical
desktop. Verify the first release in GitHub Actions and on each target OS before
announcing it.
