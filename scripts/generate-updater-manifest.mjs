import { readFile, readdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

const [directory, tag, repository = "Xennus352/DistroMigrator"] = process.argv.slice(2);
if (!directory || !tag || !repository.includes("/")) {
  throw new Error("Usage: node scripts/generate-updater-manifest.mjs <release-assets-dir> <tag> [owner/repo]");
}

const version = tag.replace(/^v/, "");
const allFiles = await readdir(directory);
const files = allFiles.filter((file) => !file.endsWith(".sig") && !file.endsWith(".txt") && file !== "latest.json");

function findSignedBundle(pattern, label, required = true) {
  const matches = files.filter((file) => pattern.test(file) && allFiles.includes(`${file}.sig`));
  if (matches.length === 0 && !required) return null;
  if (matches.length !== 1) {
    throw new Error(`Expected one signed ${label} updater bundle, found ${matches.length}: ${matches.join(", ") || "none"}`);
  }
  return matches[0];
}

async function platformEntry(file) {
  return {
    url: `https://github.com/${repository}/releases/download/${encodeURIComponent(tag)}/${encodeURIComponent(file)}`,
    signature: (await readFile(join(directory, `${file}.sig`), "utf8")).trim(),
  };
}

async function readReleaseNotes() {
  try {
    const changelog = await readFile("CHANGELOG.md", "utf8");
    const heading = new RegExp(`^##\\s+\\[?v?${version.replace(/\./g, "\\.")}\\]?[^\\n]*\\n([\\s\\S]*?)(?=^##\\s+|$)`, "m");
    const match = heading.exec(changelog);
    if (match?.[1]?.trim()) return match[1].trim().slice(0, 2000);
  } catch { /* Fall back to default release summary. */ }
  return `DistroMigrator v${version} release with multi-platform updates and improvements.`;
}

const linuxBundle = findSignedBundle(/\.AppImage$/i, "Linux AppImage", true);
const windowsBundle = findSignedBundle(/-setup\.exe$/i, "Windows NSIS", true);
const macArmBundle = findSignedBundle(/(aarch64|arm64).*\.app\.tar\.gz$/i, "macOS Apple Silicon", false);
const macX64Bundle = findSignedBundle(/(x64|x86_64).*\.app\.tar\.gz$/i, "macOS Intel", false);
const macUniversalBundle = !macArmBundle && !macX64Bundle
  ? findSignedBundle(/\.app\.tar\.gz$/i, "macOS Universal", false)
  : null;

const platforms = {
  "linux-x86_64": await platformEntry(linuxBundle),
  "windows-x86_64": await platformEntry(windowsBundle),
};

if (macArmBundle) platforms["darwin-aarch64"] = await platformEntry(macArmBundle);
if (macX64Bundle) platforms["darwin-x86_64"] = await platformEntry(macX64Bundle);
if (macUniversalBundle) {
  const entry = await platformEntry(macUniversalBundle);
  platforms["darwin-aarch64"] = entry;
  platforms["darwin-x86_64"] = entry;
}

const manifest = {
  version,
  notes: await readReleaseNotes(),
  pub_date: new Date().toISOString(),
  platforms,
};

await writeFile(join(directory, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`, { flag: "w" });
console.log(`Generated signed updater manifest for ${Object.keys(manifest.platforms).join(", ")}.`);
