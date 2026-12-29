#!/usr/bin/env node
/**
 * Synchronizes the application version across package.json, src-tauri/tauri.conf.json,
 * and src-tauri/Cargo.toml for production packaging and release builds.
 *
 * Usage: node scripts/bump-version.mjs <X.Y.Z>
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const nextVersion = (process.argv[2] ?? "").replace(/^v/, "").trim();

if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(nextVersion)) {
  console.error("Usage: node scripts/bump-version.mjs <X.Y.Z>");
  process.exit(1);
}

const pkgPath = path.join(root, "package.json");
const tauriConfPath = path.join(root, "src-tauri", "tauri.conf.json");
const cargoPath = path.join(root, "src-tauri", "Cargo.toml");

const pkg = JSON.parse(fs.readFileSync(pkgPath, "utf8"));
pkg.version = nextVersion;
fs.writeFileSync(pkgPath, `${JSON.stringify(pkg, null, 2)}\n`);

const tauriConf = JSON.parse(fs.readFileSync(tauriConfPath, "utf8"));
tauriConf.version = nextVersion;
fs.writeFileSync(tauriConfPath, `${JSON.stringify(tauriConf, null, 2)}\n`);

const cargoRaw = fs.readFileSync(cargoPath, "utf8");
const updatedCargo = cargoRaw.replace(
  /(^\[package\][\s\S]*?^version\s*=\s*")([^"]+)(")/m,
  `$1${nextVersion}$3`,
);
if (updatedCargo === cargoRaw && !cargoRaw.includes(`version = "${nextVersion}"`)) {
  console.error("Could not update version in src-tauri/Cargo.toml");
  process.exit(1);
}
fs.writeFileSync(cargoPath, updatedCargo);

console.log(`Synchronized DistroMigrator version to v${nextVersion} across package.json, tauri.conf.json, and Cargo.toml.`);
