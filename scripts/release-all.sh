#!/usr/bin/env bash
set -euo pipefail

if [[ "${1:-}" == "--help" ]]; then
  echo "Usage: bash scripts/release-all.sh [vX.Y.Z]"
  echo "Pushes the current branch and a new version tag, then starts the Windows/Linux release workflow."
  echo "Requires committed changes, matching app/Cargo versions, gh login, and the existing updater signing secret."
  exit 0
fi

cd "$(dirname "${BASH_SOURCE[0]}")/.."
for tool in git node gh; do
  command -v "$tool" >/dev/null || { echo "Install $tool first." >&2; exit 1; }
done

version=$(node -p "require('./package.json').version")
tag=${1:-v$version}
if [[ ! "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ || "$tag" != "v$version" ]]; then
  echo "Use v$version, matching package.json. Update all three version files before releasing a new version." >&2
  exit 1
fi

node --input-type=module <<'JS'
import fs from 'node:fs';
const pkg = JSON.parse(fs.readFileSync('package.json', 'utf8'));
const config = JSON.parse(fs.readFileSync('src-tauri/tauri.conf.json', 'utf8'));
const cargo = fs.readFileSync('src-tauri/Cargo.toml', 'utf8').split(/^\[/m).find(s => s.startsWith('package]'));
const cargoVersion = /^version\s*=\s*"([^"]+)"/m.exec(cargo ?? '')?.[1];
if (pkg.version !== config.version || pkg.version !== cargoVersion) {
  throw new Error('Versions must match in package.json, src-tauri/tauri.conf.json, and src-tauri/Cargo.toml.');
}
JS

if [[ -n "$(git status --porcelain)" ]]; then
  echo "Commit the app changes and release scripts first, then run this script again." >&2
  exit 1
fi
branch=$(git symbolic-ref --quiet --short HEAD) || { echo "Check out your release branch first." >&2; exit 1; }
gh auth status
repo=$(gh repo view --json nameWithOwner --jq .nameWithOwner)
if ! gh secret list --repo "$repo" --json name | node -e '
let input = "";
process.stdin.on("data", chunk => input += chunk);
process.stdin.on("end", () => {
  const secrets = JSON.parse(input);
  if (!secrets.some(secret => secret.name === "TAURI_SIGNING_PRIVATE_KEY")) {
    console.error("Set the existing updater private key as the TAURI_SIGNING_PRIVATE_KEY Actions secret first.");
    process.exitCode = 1;
  }
});'; then
  exit 1
fi

if git rev-parse --verify --quiet "refs/tags/$tag" >/dev/null; then
  echo "Tag $tag already exists. Use a new version; release tags are never overwritten." >&2
  exit 1
fi
remote_tag=$(git ls-remote --tags origin "refs/tags/$tag")
if [[ -n "$remote_tag" ]]; then
  echo "Tag $tag already exists on origin. Use a new version." >&2
  exit 1
fi

git push origin "HEAD:refs/heads/$branch"
git tag -a "$tag" -m "DistroMigrator $tag"
git push origin "refs/tags/$tag"
gh workflow run release.yml --repo "$repo" --ref "$tag" -f "tag=$tag"
echo "Release started: https://github.com/$repo/actions/workflows/release.yml"
echo "Windows x64: EXE and MSI. Linux x64: DEB, RPM, AppImage."
echo "The workflow publishes the release after validation and builds succeed."
