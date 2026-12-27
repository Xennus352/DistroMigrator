import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  BackupDocument,
  CommandPreview,
  InstallProgress,
  InstallRequest,
  InstallSummary,
  RequirementInfo,
  RequirementInstallResult,
  RestoreItem,
  RestorePreview,
  ScanResult,
  SystemInfo,
} from "../types";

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
      schemaVersion: 1,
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
    const block = (name: string, value: unknown) =>
      `<!-- distro-migrator:${name}\n${JSON.stringify(value, null, 2)}\n-->`;
    return [
      "# DistroMigrator backup",
      "Preview inventory. Open this file in the desktop app to restore packages.",
      block("metadata", metadata),
      "## System packages",
      block("packages", groups),
      "## Detected toolchains",
      block("tools", scan.system.tools),
      "## Selected configuration files",
      block("dotfiles", scan.dotfiles),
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
    const readBlock = (name: string) => {
      const marker = `<!-- distro-migrator:${name}\n`;
      const start = content.indexOf(marker);
      if (start < 0) throw new Error(`The backup is missing its ${name} block.`);
      const end = content.indexOf("-->", start + marker.length);
      if (end < 0) throw new Error(`The ${name} block is not closed.`);
      try { return JSON.parse(content.slice(start + marker.length, end)); }
      catch { throw new Error(`The ${name} block is invalid JSON.`); }
    };
    const metadata = readBlock("metadata") as BackupDocument["metadata"];
    if (metadata?.schemaVersion !== 1 || !metadata.sourceSystem?.os) {
      throw new Error("The backup metadata is invalid or uses an unsupported schema version.");
    }
    const packageGroups = readBlock("packages") as BackupDocument["packageGroups"];
    const tools = readBlock("tools") as BackupDocument["tools"];
    const dotfiles = readBlock("dotfiles") as BackupDocument["dotfiles"];
    if (!Array.isArray(packageGroups) || !Array.isArray(tools) || !Array.isArray(dotfiles)
      || !packageGroups.every((group) => typeof group.manager === "string"
        && Array.isArray(group.packages)
        && group.packages.every((record) => typeof record.name === "string"))) {
      throw new Error("The backup contains an invalid inventory block.");
    }
    return { metadata, packageGroups, tools, dotfiles };
  }
  return invoke<BackupDocument>("parse_backup_document", { content });
}

export async function prepareRestore(
  document: BackupDocument,
  targetSystem: SystemInfo,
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
          selected: supported,
          warning: supported ? null : "This manager is unavailable in the browser preview.",
        };
      }),
    );
    return { items, warnings: [] };
  }
  return invoke<RestorePreview>("prepare_restore_preview", { document, targetSystem });
}

export async function previewInstall(
  manager: string,
  packages: string[],
): Promise<CommandPreview[]> {
  if (!isNative) {
    return packages.map((name) => ({
      manager,
      executable: manager,
      args: ["install", name],
      display: `${manager} install ${name}`,
    }));
  }
  return invoke<CommandPreview[]>("preview_package_command", { manager, packages });
}

export async function installPackages(request: InstallRequest): Promise<InstallSummary> {
  if (!isNative) {
    throw new Error("Package installation requires the DistroMigrator desktop app.");
  }
  return invoke<InstallSummary>("install_package_batch", { request });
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
