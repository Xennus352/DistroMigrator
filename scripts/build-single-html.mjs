// Turns the Vite single-file build into one HTML file with no external URLs.
// Only a fixed allowlist of assets is inlined, and large files are skipped so
// the result stays a few megabytes.
import { readFile, writeFile } from "node:fs/promises";
import path from "node:path";

const root = process.cwd();
const dist = path.join(root, "dist-single");
const out = path.join(root, "distromigrator-preview.html");

const mime = {
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".mp3": "audio/mpeg",
};

// The favicon is 670 kB. A tiny inline mark keeps the file small.
const TINY_FAVICON =
  "data:image/svg+xml," +
  encodeURIComponent(
    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'><rect width='64' height='64' rx='14' fill='#171a1f'/><path d='M18 44V20h10l4 12 4-12h10v24h-7V30l-5 14h-4l-5-14v14z' fill='#fcf9f2'/></svg>",
  );

const allow = [
  ["/dm.png", null],
  ["/brand/logo-v2.svg", "brand/logo-v2-96.png"],
  ["/brand/logo-v2-256.png", "brand/logo-v2-256.png"],
  ["/brand/logo-v2-96.png", "brand/logo-v2-96.png"],
  ["/arch-logo.svg", "arch-logo.svg"],
  ["/ubuntu-logo.svg", "ubuntu-logo.svg"],
  ["/kali-logo.svg", "kali-logo.svg"],
  ["/parrot-logo.svg", "parrot-logo.svg"],
  ["/debian-logo.svg", "debian-logo.svg"],
  ["/fedora-logo.svg", "fedora-logo.svg"],
  ["/atio.mp3", "atio.mp3"],
];

async function dataUri(file) {
  const ext = path.extname(file).toLowerCase();
  const body = await readFile(file);
  return `data:${mime[ext] ?? "application/octet-stream"};base64,${body.toString("base64")}`;
}

let html = await readFile(path.join(dist, "index.html"), "utf8");

for (const match of [...html.matchAll(/<link rel="stylesheet"[^>]*href="([^"]+)"[^>]*>/g)]) {
  const css = await readFile(path.join(dist, match[1]), "utf8");
  // Use a function so `$` sequences in the CSS are not treated as patterns.
  html = html.replace(match[0], () => `<style>\n${css}\n</style>`);
}

for (const match of [...html.matchAll(/<script[^>]*src="([^"]+)"[^>]*>\s*<\/script>/g)]) {
  const js = await readFile(path.join(dist, match[1]), "utf8");
  html = html.replace(match[0], () => `<script type="module">\n${js}\n</script>`);
}

for (const [url, file] of allow) {
  const uri = file ? await dataUri(path.join(root, "public", file)) : TINY_FAVICON;
  // Replace the relative `./` form first so `/dm.png` does not leave a stray dot.
  for (const variant of [`.${url}`, url]) {
    if (!html.includes(variant)) continue;
    html = html.split(variant).join(uri);
  }
}

const leftovers = [...html.matchAll(/(?:src|href)="(\.?\/[^"]+)"/g)].map((m) => m[1]);
await writeFile(out, html);
console.log(`Wrote ${path.relative(root, out)} (${(html.length / 1024 / 1024).toFixed(2)} MB)`);
console.log(leftovers.length ? `Unresolved local URLs: ${[...new Set(leftovers)].join(", ")}` : "No local URLs left.");
