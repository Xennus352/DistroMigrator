# Backup & recovery

This repository keeps the **source** of DistroMigrator. Generated and heavy folders are
not tracked so the history stays small:

- `node_modules/` — reinstall with `pnpm install`
- `dist/` — rebuilt with `pnpm build`
- `src-tauri/target/` — rebuilt by Cargo / Tauri
- `dist-verified/` — local validation output
- `.freebuff/` — Freebuff Desktop metadata

## Restore from this repository

```bash
git clone <repo-url> distromigrator   # or copy this folder / restore the tag
cd distromigrator
git checkout v0.1.0-initial           # optional: start from the tagged snapshot
pnpm install
pnpm dev                              # browser preview on http://localhost:1420
pnpm build                            # type-check + production frontend build
```

Native desktop build (Linux):

```bash
pnpm tauri build --bundles deb,rpm
```

Installers are written to:

- `src-tauri/target/release/bundle/deb/DistroMigrator_0.1.0_amd64.deb`
- `src-tauri/target/release/bundle/rpm/DistroMigrator-0.1.0-1.x86_64.rpm`

These installers are **not** tracked by git; rebuild them after restoring.

## Tagged snapshots

- `v0.1.0-initial` — first source snapshot after importing the project.

Create a new recovery point at any time:

```bash
git add -A
git commit -m "Describe the change"
git tag backup-$(date +%Y%m%d-%H%M)
```

## Optional source archive

`backups/` (gitignored) can hold portable archives:

```bash
mkdir -p backups
tar -czf backups/distromigrator-src-$(date +%Y%m%d).tar.gz \
  --exclude=node_modules --exclude=src-tauri/target \
  --exclude=dist --exclude=dist-verified --exclude=.freebuff \
  --exclude=backups .
```

Keep a copy of that archive off the machine (USB drive or cloud storage) for a real
off-site backup.
