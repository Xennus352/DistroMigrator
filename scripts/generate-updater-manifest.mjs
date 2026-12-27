import { readFile, readdir, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";

const [directory, tag, repository = "Xennus352/DistroMigrator"] = process.argv.slice(2);
if (!directory || !tag || !repository.includes("/")) {
  throw new Error("Usage: node scripts/generate-updater-manifest.mjs <release-assets-dir> <tag> [owner/repo]");
}

const allFiles = await readdir(directory);
const files = allFiles.filter((file) => !file.endsWith(".sig") && !file.endsWith(".txt") && file !== "latest.json");
function findSignedBundle(pattern, label) {
  const matches = files.filter((file) => pattern.test(file) && allFiles.includes(`${file}.sig`));
  if (matches.length !== 1) throw new Error(`Expected one signed ${label} updater bundle, found ${matches.length}: ${matches.join(", ") || "none"}`);
  return matches[0];
}

const linuxBundle = findSignedBundle(/\.AppImage\.tar\.gz$/i, "Linux AppImage");
const windowsBundle = findSignedBundle(/\.nsis\.zip$/i, "Windows NSIS");
async function platformEntry(file) {
  return {
    url: `https://github.com/${repository}/releases/download/${encodeURIComponent(tag)}/${encodeURIComponent(file)}`,
    signature: (await readFile(join(directory, `${file}.sig`), "utf8")).trim(),
  };
}

const manifest = {
  version: tag.replace(/^v/, ""),
  pub_date: new Date().toISOString(),
  platforms: {
    "linux-x86_64": await platformEntry(linuxBundle),
    "windows-x86_64": await platformEntry(windowsBundle),
  },
};
await writeFile(join(directory, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`, { flag: "wx" });
console.log(`Generated signed updater manifest for ${Object.keys(manifest.platforms).join(" and ")}.`);
