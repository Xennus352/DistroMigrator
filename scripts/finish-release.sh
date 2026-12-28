#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
gh auth status
gh auth setup-git
key=.release-keys/distromigrator.key
if [[ ! -s "$key" ]]; then
  echo "Missing $key. Restore the dedicated signing key backup." >&2
  exit 1
fi
gh secret set TAURI_SIGNING_PRIVATE_KEY --repo Xennus352/DistroMigrator < "$key"
printf '%s' '' | gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD --repo Xennus352/DistroMigrator
git fetch origin
git rebase origin/main
(
  cd ../DistroMigratorPanel
  if [[ -n "$(git status --porcelain)" ]]; then
    echo "Dashboard has uncommitted changes. Commit them before running this script." >&2
    exit 1
  fi
  bun test
  bun run build
  git fetch origin
  git rebase origin/main
  git push origin HEAD:main
)
bash scripts/release-all.sh
