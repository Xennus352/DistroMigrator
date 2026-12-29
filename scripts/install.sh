#!/usr/bin/env bash
set -euo pipefail

REPO="Xennus352/DistroMigrator"
API_URL="https://api.github.com/repos/${REPO}/releases/latest"
FORMAT="${DISTROMIGRATOR_FORMAT:-auto}"

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Error: required command '$1' was not found." >&2
    exit 1
  fi
}

need_cmd curl
need_cmd python3

OS="$(uname -s)"
ARCH="$(uname -m)"

echo "Fetching latest DistroMigrator release from GitHub..."
RELEASE_JSON="$(curl -fsSL -H 'Accept: application/vnd.github+json' -H 'User-Agent: DistroMigrator-Installer' "$API_URL")"

select_asset() {
  python3 - "$OS" "$ARCH" "$FORMAT" <<'PY' "$RELEASE_JSON"
import json, sys, shutil

os_name, arch, fmt = sys.argv[1], sys.argv[2], sys.argv[3].lower()
data = json.loads(sys.argv[4])
assets = data.get("assets") or []

def find_ext(exts, arch_hints=()):
    for a in assets:
        name = a.get("name", "")
        if any(name.endswith(e) for e in exts):
            if not arch_hints or any(h in name.lower() for h in arch_hints):
                return a
    return None

chosen = None
if os_name == "Darwin":
    hints = ("aarch64", "arm64") if arch in ("arm64", "aarch64") else ("x64", "x86_64")
    chosen = find_ext((".dmg",), hints) or find_ext((".dmg",))
elif os_name == "Linux":
    if fmt == "auto":
        if shutil.which("apt-get") or shutil.which("dpkg"):
            fmt = "deb"
        elif shutil.which("dnf") or shutil.which("rpm"):
            fmt = "rpm"
        else:
            fmt = "appimage"
    if fmt == "deb":
        chosen = find_ext((".deb",))
    elif fmt == "rpm":
        chosen = find_ext((".rpm",))
    elif fmt == "appimage":
        chosen = find_ext((".AppImage",))
    if not chosen:
        chosen = find_ext((".AppImage", ".deb", ".rpm"))

checksums = next((a for a in assets if a.get("name") == "CHECKSUMS.txt"), None)
if not chosen:
    print("ERR:No matching package found for this platform.", file=sys.stderr)
    sys.exit(1)

print(data.get("tag_name", "latest"))
print(chosen["name"])
print(chosen["browser_download_url"])
print(checksums["browser_download_url"] if checksums else "")
PY
}

mapfile -t INFO < <(select_asset)
TAG="${INFO[0]}"
FILENAME="${INFO[1]}"
DOWNLOAD_URL="${INFO[2]}"
CHECKSUMS_URL="${INFO[3]:-}"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

TARGET_FILE="${TMP_DIR}/${FILENAME}"
echo "Downloading DistroMigrator ${TAG} (${FILENAME})..."
curl -fL --progress-bar -o "$TARGET_FILE" "$DOWNLOAD_URL"

if [[ -n "$CHECKSUMS_URL" ]]; then
  echo "Verifying SHA-256 checksum..."
  curl -fsSL -o "${TMP_DIR}/CHECKSUMS.txt" "$CHECKSUMS_URL"
  EXPECTED="$(grep -E "[[:space:]]\*?(.*/)?${FILENAME}$" "${TMP_DIR}/CHECKSUMS.txt" | awk '{print $1}' | head -n1 || true)"
  if [[ -n "$EXPECTED" ]]; then
    if command -v sha256sum >/dev/null 2>&1; then
      ACTUAL="$(sha256sum "$TARGET_FILE" | awk '{print $1}')"
    else
      ACTUAL="$(shasum -a 256 "$TARGET_FILE" | awk '{print $1}')"
    fi
    if [[ "$EXPECTED" != "$ACTUAL" ]]; then
      echo "Checksum verification failed!" >&2
      echo "Expected: $EXPECTED" >&2
      echo "Actual:   $ACTUAL" >&2
      exit 1
    fi
    echo "SHA-256 verified."
  fi
fi

case "$FILENAME" in
  *.deb)
    echo "Installing Debian/Ubuntu package..."
    sudo apt-get install -y "$TARGET_FILE" || (sudo dpkg -i "$TARGET_FILE" && sudo apt-get install -f -y)
    ;;
  *.rpm)
    echo "Installing RPM package..."
    if command -v dnf >/dev/null 2>&1; then
      sudo dnf install -y "$TARGET_FILE"
    elif command -v zypper >/dev/null 2>&1; then
      sudo zypper --non-interactive install "$TARGET_FILE"
    else
      sudo rpm -Uvh "$TARGET_FILE"
    fi
    ;;
  *.AppImage)
    INSTALL_DIR="${HOME}/.local/bin"
    mkdir -p "$INSTALL_DIR"
    cp "$TARGET_FILE" "${INSTALL_DIR}/DistroMigrator.AppImage"
    chmod +x "${INSTALL_DIR}/DistroMigrator.AppImage"
    echo "Installed AppImage to ${INSTALL_DIR}/DistroMigrator.AppImage"
    ;;
  *.dmg)
    echo "Mounting macOS disk image..."
    MOUNT_DIR="$(hdiutil attach "$TARGET_FILE" -nobrowse -readonly | awk '/\/Volumes\// {for(i=3;i<=NF;i++) printf "%s ", $i; print ""}' | sed 's/ *$//')"
    trap '[[ -n "${MOUNT_DIR:-}" ]] && hdiutil detach "$MOUNT_DIR" -quiet || true; rm -rf "$TMP_DIR"' EXIT
    APP_PATH="$(find "$MOUNT_DIR" -maxdepth 2 -name '*.app' | head -n1)"
    if [[ -z "$APP_PATH" ]]; then
      echo "Could not find .app bundle inside DMG." >&2
      exit 1
    fi
    rm -rf "/Applications/$(basename "$APP_PATH")"
    cp -R "$APP_PATH" /Applications/
    echo "Installed $(basename "$APP_PATH") into /Applications."
    ;;
  *)
    echo "Downloaded package saved at: $TARGET_FILE"
    ;;
esac

echo "DistroMigrator ${TAG} installation complete!"
