import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  AppBuildInfo,
  BackupDocument,
  BackupHistoryEntry,
  BackupVerification,
  CommandPreview,
  InstallProgress,
  InstallRequest,
  InstallSummary,
  PackageInstallSpec,
  RequirementInfo,
  RequirementInstallResult,
  RestoreItem,
  RestorePreview,
  ScanResult,
  SystemInfo,
} from "../types";
import type { ActivityRecord } from "../features/dynamic-island/DynamicIslandContext";

export const isNative = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const demoSystem: SystemInfo = {
  os: "Linux",
  osName: "linux",
  architecture: "x86_64",
  distro: {
    id: "arch",
    name: "Arch Linux",
    version: "rolling",
    codename: "",
    family: "arch",
    variant: "Arch Linux",
  },
  packageManagers: [
    { id: "pacman", name: "Pacman", available: true, version: "pacman v7.0.0", scope: "system" },
    { id: "yay", name: "yay", available: true, version: "12.4.1", scope: "aur" },
    { id: "flatpak", name: "Flatpak", available: true, version: "1.14.6", scope: "cross-distro" },
  ],
  tools: [
    { id: "git", name: "Git", version: "git version 2.48.1", path: "/usr/bin/git" },
    { id: "node", name: "Node.js", version: "v22.13.0", path: "/usr/bin/node" },
    { id: "python", name: "Python 3", version: "Python 3.13.1", path: "/usr/bin/python" },
    { id: "cargo", name: "Cargo", version: "cargo 1.84.1", path: "/usr/bin/cargo" },
  ],
  detectedAt: new Date().toISOString(),
};

const demoScan: ScanResult = {
  system: demoSystem,
  packages: [
    { name: "git", version: "", manager: "pacman", explicitlyInstalled: true },
    { name: "firefox", version: "", manager: "pacman", explicitlyInstalled: true },
    { name: "neovim", version: "", manager: "pacman", explicitlyInstalled: true },
    { name: "ripgrep", version: "", manager: "pacman", explicitlyInstalled: true },
    { name: "nodejs", version: "", manager: "pacman", explicitlyInstalled: true },
    { name: "python", version: "", manager: "pacman", explicitlyInstalled: true },
    { name: "org.mozilla.firefox", version: "", manager: "flatpak", explicitlyInstalled: true },
  ],
  dotfiles: [],
  warnings: [],
};

const delay = (milliseconds: number) =>
  new Promise<void>((resolve) => window.setTimeout(resolve, milliseconds));

export async function detectSystem(): Promise<SystemInfo> {
  if (!isNative) return demoSystem;
  return invoke<SystemInfo>("detect_system_command");
}

export async function scanSystem(paths: string[]): Promise<ScanResult> {
  if (!isNative) {
    await delay(650);
    return { ...demoScan, dotfiles: paths.map((sourcePath) => ({ sourcePath, entries: [] })) };
  }
  return invoke<ScanResult>("scan_system", { paths });
}

export async function createBackupMarkdown(scan: ScanResult): Promise<string> {
  if (!isNative) {
    const metadata = {
      schemaVersion: 2,
      exportedAt: new Date().toISOString(),
      sourceSystem: scan.system,
      application: "DistroMigrator",
    };
    const groups = scan.packages.reduce<BackupDocument["packageGroups"]>((all, record) => {
      const group = all.find((entry) => entry.manager === record.manager);
      if (group) group.packages.push(record);
      else all.push({ manager: record.manager, packages: [record] });
      return all;
    }, []);
    const payloads = [metadata, groups, scan.system.tools, scan.dotfiles].map((value) => JSON.stringify(value, null, 2));
    const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(payloads.map((value) => `${value}\n`).join("")));
    const hash = Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, "0")).join("");
    const block = (name: string, payload: string) =>
      `<!-- distro-migrator:${name}\n${payload}\n-->`;
    return [
      "# DistroMigrator backup",
      "Preview inventory. Open this file in the desktop app to restore packages.",
      block("metadata", payloads[0]),
      "## System packages",
      block("packages", payloads[1]),
      "## Detected toolchains",
      block("tools", payloads[2]),
      "## Selected configuration files",
      block("dotfiles", payloads[3]),
      block("integrity", JSON.stringify(hash)),
    ].join("\n\n");
  }
  return invoke<string>("create_backup_markdown", { scan });
}

export async function saveBackup(markdown: string): Promise<string | null> {
  if (!isNative) {
    const blob = new Blob([markdown], { type: "text/markdown" });
    const anchor = document.createElement("a");
    const url = URL.createObjectURL(blob);
    anchor.href = url;
    anchor.download = "distromigrator-backup.md";
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);
    return "distromigrator-backup.md";
  }

  const path = await save({
    defaultPath: "distromigrator-backup.md",
    filters: [{ name: "Markdown backup", extensions: ["md"] }],
  });
  if (!path) return null;
  return invoke<string>("save_backup_file", { path, markdown });
}

export async function listBackupHistory(): Promise<BackupHistoryEntry[]> {
  if (!isNative) return [];
  return invoke<BackupHistoryEntry[]>("list_backup_history");
}

export async function recordBackupHistory(entry: BackupHistoryEntry): Promise<BackupHistoryEntry[]> {
  if (!isNative) return [];
  return invoke<BackupHistoryEntry[]>("record_backup_history", { entry });
}

export async function verifyBackupHistory(path: string): Promise<BackupVerification> {
  if (!isNative) throw new Error("Backup verification requires the desktop app.");
  return invoke<BackupVerification>("verify_backup_history", { path });
}

export async function exportActivityLog(activities: ActivityRecord[], system: SystemInfo | null, appVersion: string): Promise<string | null> {
  const lines = [
    "# DistroMigrator activity log",
    "",
    `- Exported: ${new Date().toISOString()}`,
    `- Application version: ${appVersion}`,
    `- Operating system: ${system?.distro?.name ?? system?.os ?? "not detected"}`,
    `- Architecture: ${system?.architecture ?? "not detected"}`,
    "",
    "This file contains recent operation and notification messages. Review it for local paths or package names before sharing.",
    "",
    "## Events",
    "",
    ...(activities.length ? activities.map((entry) => `- ${new Date(entry.createdAt).toISOString()} [${entry.kind.toUpperCase()}] ${entry.title}: ${entry.message}`) : ["- No activity has been recorded in this app profile."]),
    "",
  ];
  const content = lines.join("\n");
  if (!isNative) {
    const blob = new Blob([content], { type: "text/markdown" });
    const anchor = document.createElement("a");
    const url = URL.createObjectURL(blob);
    anchor.href = url;
    anchor.download = "distromigrator-activity-log.md";
    anchor.click();
    window.setTimeout(() => URL.revokeObjectURL(url), 1000);
    return "distromigrator-activity-log.md";
  }
  const path = await save({ defaultPath: "distromigrator-activity-log.md", filters: [{ name: "Markdown log", extensions: ["md"] }] });
  if (!path) return null;
  return invoke<string>("save_activity_log", { path, content });
}

export async function chooseFiles(): Promise<string[]> {
  if (!isNative) return [];
  const selection = await open({
    multiple: true,
    directory: false,
    title: "Choose configuration files",
  });
  if (!selection) return [];
  return Array.isArray(selection) ? selection : [selection];
}

export async function chooseFolder(): Promise<string[]> {
  if (!isNative) return [];
  const selection = await open({
    multiple: false,
    directory: true,
    title: "Choose a configuration folder",
  });
  if (!selection || Array.isArray(selection)) return [];
  return [selection];
}

export async function importBackup(): Promise<{ path: string; content: string } | null> {
  if (!isNative) {
    return new Promise((resolve, reject) => {
      const input = document.createElement("input");
      input.type = "file";
      input.accept = ".md,text/markdown";
      input.addEventListener("change", () => {
        const file = input.files?.[0];
        if (!file) { resolve(null); return; }
        if (file.size > 16 * 1024 * 1024) {
          reject(new Error("This backup is larger than the 16 MB import limit."));
          return;
        }
        file.text().then((content) => resolve({ path: file.name, content }), reject);
      }, { once: true });
      input.addEventListener("cancel", () => resolve(null), { once: true });
      input.click();
    });
  }
  const path = await open({
    multiple: false,
    directory: false,
    title: "Open a DistroMigrator backup",
    filters: [{ name: "Markdown backup", extensions: ["md"] }],
  });
  if (!path || Array.isArray(path)) return null;
  const content = await invoke<string>("read_backup_file_command", { path });
  return { path, content };
}

export async function parseBackup(content: string): Promise<BackupDocument> {
  if (!isNative) {
    if (new TextEncoder().encode(content).length > 16 * 1024 * 1024) throw new Error("This backup is larger than the 16 MB import limit.");
    const payloads: string[] = [];
    const readBlock = (name: string) => {
      const marker = `<!-- distro-migrator:${name}\n`;
      const start = content.indexOf(marker);
      if (start < 0) throw new Error(`The backup is missing its ${name} block.`);
      if (content.indexOf(marker, start + marker.length) >= 0) throw new Error(`The backup has duplicate ${name} blocks.`);
      const end = content.indexOf("-->", start + marker.length);
      if (end < 0) throw new Error(`The ${name} block is not closed.`);
      const payload = content.slice(start + marker.length, end).trim();
      if (name !== "integrity") payloads.push(payload);
      try { return JSON.parse(payload); }
      catch { throw new Error(`The ${name} block is invalid JSON.`); }
    };
    const metadata = readBlock("metadata") as BackupDocument["metadata"];
    if (![1, 2].includes(metadata?.schemaVersion) || metadata.application !== "DistroMigrator" || !metadata.sourceSystem?.os) {
      throw new Error("The backup metadata is invalid or uses an unsupported schema version.");
    }
    const packageGroups = readBlock("packages") as BackupDocument["packageGroups"];
    const tools = readBlock("tools") as BackupDocument["tools"];
    const dotfiles = readBlock("dotfiles") as BackupDocument["dotfiles"];
    if (metadata.schemaVersion === 2) {
      const expected = readBlock("integrity");
      const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(payloads.map((value) => `${value}\n`).join("")));
      const actual = Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, "0")).join("");
      if (actual !== expected) throw new Error("Backup integrity check failed. The Markdown inventory was changed or damaged.");
    }
    if (!Array.isArray(packageGroups) || !Array.isArray(tools) || !Array.isArray(dotfiles)
      || !packageGroups.every((group) => typeof group.manager === "string"
        && Array.isArray(group.packages)
        && group.packages.every((record) => typeof record.name === "string"))) {
      throw new Error("The backup contains an invalid inventory block.");
    }
    const seen = new Set<string>();
    for (const group of packageGroups) for (const record of group.packages) {
      if (record.manager !== group.manager || seen.has(`${group.manager}\0${record.name}`)) throw new Error("The backup contains a mismatched or duplicate package entry.");
      seen.add(`${group.manager}\0${record.name}`);
    }
    const seenPaths = new Set<string>();
    for (const backup of dotfiles) {
      if (!backup || !Array.isArray(backup.entries)) throw new Error("The backup contains an invalid configuration group.");
      for (const entry of backup.entries) {
      if (!entry || typeof entry.path !== "string" || typeof entry.content !== "string" || !Number.isSafeInteger(entry.size)) throw new Error("The backup contains an invalid configuration entry.");
      const normalized = entry.path?.replaceAll("\\", "/");
      if (!normalized || normalized.startsWith("/") || normalized.includes(":") || normalized.split("/").some((part: string) => !part || part === "." || part === "..") || seenPaths.has(normalized)) throw new Error("The backup contains an unsafe configuration path.");
      const size = entry.encoding === "utf-8" ? new TextEncoder().encode(entry.content).length
        : entry.encoding === "base64" ? (() => { try { return atob(entry.content).length; } catch { throw new Error("The backup contains invalid base64 configuration content."); } })()
          : -1;
      if (size < 0 || size > 2 * 1024 * 1024 || size !== entry.size) throw new Error("The backup contains an invalid configuration file size or encoding.");
      seenPaths.add(normalized);
      }
    }
    for (const path of seenPaths) if ([...seenPaths].some((other) => other !== path && other.startsWith(`${path}/`))) throw new Error("The backup contains a file and a nested path with the same name.");
    return { metadata, packageGroups, tools, dotfiles };
  }
  return invoke<BackupDocument>("parse_backup_document", { content });
}

export async function prepareRestore(
  document: BackupDocument,
  targetSystem: SystemInfo,
  allowOnlineLookup = false,
): Promise<RestorePreview> {
  if (!isNative) {
    const items: RestoreItem[] = document.packageGroups.flatMap((group) =>
      group.packages.map((record) => {
        const supported = targetSystem.packageManagers.some(
          (manager) => manager.id === group.manager && manager.available,
        );
        return {
          originalName: record.name,
          targetName: record.name,
          sourceManager: group.manager,
          targetManager: supported ? group.manager : "",
          supported,
          selected: false,
          installed: null,
          warning: supported ? null : "This manager is unavailable in the browser preview.",
          importedVersion: record.version ?? "",
          installedVersion: null,
          latestVersion: null,
          updateAvailable: false,
          resolutionStatus: supported ? "available" : "unavailable",
          exclusiveOs: null,
        };
      }),
    );
    return { items, warnings: [] };
  }
  return invoke<RestorePreview>("prepare_restore_preview", {
    document,
    targetSystem,
    allowOnlineLookup,
  });
}

export async function previewInstall(
  manager: string,
  packages: string[],
  packageSpecs: PackageInstallSpec[] = [],
): Promise<CommandPreview[]> {
  if (!isNative) {
    return packages.map((name) => {
      const spec = packageSpecs.find((s) => s.name === name);
      const suffix = spec && !spec.useLatest && spec.version ? `=${spec.version}` : "";
      return {
        manager,
        executable: manager,
        args: ["install", `${name}${suffix}`],
        display: `${manager} install ${name}${suffix}`,
      };
    });
  }
  return invoke<CommandPreview[]>("preview_package_command", {
    manager,
    packages,
    packageSpecs,
  });
}

export async function getAppBuildInfo(): Promise<AppBuildInfo> {
  if (!isNative) {
    return {
      version: "0.1.2",
      packageFormat: "Web Preview",
      targetOs: "browser",
      targetArch: "wasm",
      buildProfile: "preview",
      uninstallSupported: false,
      uninstallHint: "Install the desktop app to manage application updates and uninstallation.",
    };
  }
  return invoke<AppBuildInfo>("get_app_build_info");
}

export async function installPackages(request: InstallRequest): Promise<InstallSummary> {
  if (!isNative) {
    throw new Error("Package installation requires the DistroMigrator desktop app.");
  }
  return invoke<InstallSummary>("install_package_batch", { request });
}

export async function cancelInstallation(jobId: string): Promise<void> {
  if (!isNative) return;
  await invoke<void>("cancel_installation", { jobId });
}

export async function extractConfiguration(document: BackupDocument): Promise<string | null> {
  if (!isNative) throw new Error("Configuration extraction requires the desktop app.");
  const destination = await open({ directory: true, multiple: false, title: "Choose a folder for extracted configuration" });
  if (!destination || typeof destination !== "string") return null;
  return invoke<string>("extract_configuration", { document, destination });
}

export async function listenInstallProgress(
  handler: (progress: InstallProgress) => void,
): Promise<UnlistenFn> {
  if (!isNative) return () => undefined;
  return listen<InstallProgress>("install-progress", (event) => handler(event.payload));
}

export async function checkRequirements(): Promise<RequirementInfo[]> {
  if (!isNative) return [];
  return invoke<RequirementInfo[]>("check_requirements_command");
}

export async function installRequirement(id: string): Promise<RequirementInstallResult> {
  if (!isNative) {
    return {
      id,
      success: false,
      message: "Requirement installation requires the DistroMigrator desktop app.",
      output: "",
    };
  }
  return invoke<RequirementInstallResult>("install_requirement_command", { id });
}


export async function uninstallApplication(): Promise<boolean> {
  if (!isNative) throw new Error("Uninstall requires the installed Windows desktop app.");
  return invoke<boolean>("uninstall_application");
}
