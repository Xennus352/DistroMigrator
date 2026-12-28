"""Check the actual DEB payload for launcher, icon and AppStream metadata."""
import io
import sys
import tarfile
import xml.etree.ElementTree as ET
from pathlib import Path

directory = Path(sys.argv[1])
bundles = list(directory.glob("*.deb"))
if len(bundles) != 1:
    raise SystemExit(f"Expected one DEB in {directory}, found {len(bundles)}")
data = bundles[0].read_bytes()
assert data[:8] == b"!<arch>\n", "Invalid DEB archive"
position = 8
archives = {}
while position < len(data):
    header = data[position:position + 60]
    name = header[:16].decode().strip().rstrip("/")
    size = int(header[48:58])
    payload = data[position + 60:position + 60 + size]
    position += 60 + size + size % 2
    if name.startswith(("data.tar", "control.tar")):
        archives[name.split(".")[0]] = tarfile.open(fileobj=io.BytesIO(payload))

payload = archives["data"]
files = {member.name.removeprefix("./"): member for member in payload.getmembers()}
launcher = payload.extractfile(files["usr/share/applications/DistroMigrator.desktop"]).read().decode()
assert "Icon=distromigrator\n" in launcher and "Exec=distromigrator\n" in launcher
icon = payload.extractfile(files["usr/share/icons/hicolor/512x512/apps/distromigrator.png"]).read()
assert icon[:8] == b"\x89PNG\r\n\x1a\n"
metadata = ET.fromstring(payload.extractfile(files["usr/share/metainfo/com.itlens.distromigrator.metainfo.xml"]).read())
assert metadata.findtext("project_license") == "Apache-2.0"
assert metadata.findtext("icon") == "distromigrator"
assert metadata.findtext("launchable") == "DistroMigrator.desktop"
control_files = {member.name.removeprefix("./"): member for member in archives["control"].getmembers()}
assert "postinst" in control_files and "postrm" in control_files
print(f"Verified launcher, icon, license, AppStream metadata and cache hooks: {bundles[0].name}")
