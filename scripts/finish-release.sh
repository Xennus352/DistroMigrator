#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
gh auth status
key=.release-keys/distromigrator.key
if [[ ! -s "$key" ]]; then
  echo "Missing $key. Restore the dedicated signing key backup." >&2
  exit 1
fi
gh secret set TAURI_SIGNING_PRIVATE_KEY --repo Xennus352/DistroMigrator < "$key"
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD --repo Xennus352/DistroMigrator --body ''
git fetch origin
git rebase origin/main
bash scripts/release-all.sh
