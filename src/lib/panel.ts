import { invoke } from "@tauri-apps/api/core";
import { isNative } from "./tauri";

export const PANEL_ORIGIN = "https://distro-migrator.vercel.app";
const panelPaths = {
  releases: "/downloads",
  guides: "/docs",
  community: "/forum",
} as const;

export type AppControlInfo = {
  maintenanceMode: boolean;
  maintenanceMessage: string;
  minSupportedVersion: string;
  recommendedVersion: string;
  forceUpdate: boolean;
  autoUpdateEnabled: boolean;
  updateChannel: "stable" | "development";
  announcementTitle: string;
  announcementBody: string;
  announcementTone: "info" | "success" | "warn";
  communityEnabled: boolean;
  reportsEnabled: boolean;
  downloadsEnabled: boolean;
  updatedAt: string;
};

export type PanelInfo = {
  release: {
    version: string;
    channel: "stable" | "development";
    publishedAt: string | null;
    platforms?: string[];
    artifactCount?: number;
    notes?: string[];
  } | null;
  message: { title: string; intro: string } | null;
  appControl: AppControlInfo | null;
  managedDownloadCount: number;
  contentAvailable: boolean;
  revision?: string;
  serverTime?: string;
};

export function parsePanelInfo(data: unknown): PanelInfo {
  if (!data || typeof data !== "object") throw new Error("The dashboard returned invalid data.");
  const value = data as Record<string, unknown>;
  const rawRelease = value.release && typeof value.release === "object" ? value.release as Record<string, unknown> : null;
  const rawMessage = value.message && typeof value.message === "object" ? value.message as Record<string, unknown> : null;
  const rawControl = value.appControl && typeof value.appControl === "object" ? value.appControl as Record<string, unknown> : null;

  const release: PanelInfo["release"] = rawRelease && /^\d+\.\d+\.\d+$/.test(String(rawRelease.version)) && (rawRelease.channel === "stable" || rawRelease.channel === "development")
    ? {
        version: String(rawRelease.version),
        channel: rawRelease.channel,
        publishedAt: typeof rawRelease.publishedAt === "string" ? rawRelease.publishedAt : null,
        platforms: Array.isArray(rawRelease.platforms) ? rawRelease.platforms.map(String) : undefined,
        artifactCount: typeof rawRelease.artifactCount === "number" ? rawRelease.artifactCount : undefined,
        notes: Array.isArray(rawRelease.notes) ? rawRelease.notes.map(String) : undefined,
      }
    : null;

  const message = rawMessage && typeof rawMessage.title === "string"
    ? {
        title: rawMessage.title.slice(0, 160),
        intro: typeof rawMessage.intro === "string" ? rawMessage.intro.slice(0, 500) : "",
      }
    : null;

  const appControl: AppControlInfo | null = rawControl
    ? {
        maintenanceMode: rawControl.maintenanceMode === true,
        maintenanceMessage: typeof rawControl.maintenanceMessage === "string" ? rawControl.maintenanceMessage.slice(0, 500) : "",
        minSupportedVersion: typeof rawControl.minSupportedVersion === "string" ? rawControl.minSupportedVersion : "0.1.0",
        recommendedVersion: typeof rawControl.recommendedVersion === "string" ? rawControl.recommendedVersion : "",
        forceUpdate: rawControl.forceUpdate === true,
        autoUpdateEnabled: rawControl.autoUpdateEnabled !== false,
        updateChannel: rawControl.updateChannel === "development" ? "development" : "stable",
        announcementTitle: typeof rawControl.announcementTitle === "string" ? rawControl.announcementTitle.slice(0, 160) : "",
        announcementBody: typeof rawControl.announcementBody === "string" ? rawControl.announcementBody.slice(0, 500) : "",
        announcementTone: rawControl.announcementTone === "success" || rawControl.announcementTone === "warn" ? rawControl.announcementTone : "info",
        communityEnabled: rawControl.communityEnabled !== false,
        reportsEnabled: rawControl.reportsEnabled !== false,
        downloadsEnabled: rawControl.downloadsEnabled !== false,
        updatedAt: typeof rawControl.updatedAt === "string" ? rawControl.updatedAt : "",
      }
    : null;

  const managedDownloadCount = typeof value.managedDownloadCount === "number" && Number.isSafeInteger(value.managedDownloadCount)
    ? Math.max(0, value.managedDownloadCount)
    : 0;

  return {
    release,
    message,
    appControl,
    managedDownloadCount,
    contentAvailable: value.contentAvailable === true,
    revision: typeof value.revision === "string" ? value.revision : undefined,
    serverTime: typeof value.serverTime === "string" ? value.serverTime : undefined,
  };
}

export async function fetchPanelInfo(signal?: AbortSignal): Promise<PanelInfo> {
  const response = await fetch(`${PANEL_ORIGIN}/api/desktop`, {
    signal,
    cache: "no-store",
    headers: { "X-DistroMigrator-Client": "desktop" },
  });
  if (!response.ok) throw new Error("The dashboard is unavailable.");
  return parsePanelInfo(await response.json());
}

export function subscribeToPanel(
  onUpdate: (info: PanelInfo) => void,
  onStatus?: (connected: boolean) => void,
): () => void {
  let closed = false;
  let source: EventSource | null = null;
  let fallbackTimer: number | null = null;

  const poll = async () => {
    try {
      const info = await fetchPanelInfo();
      if (!closed) {
        onStatus?.(true);
        onUpdate(info);
      }
    } catch {
      if (!closed) onStatus?.(false);
    }
  };

  if (typeof EventSource !== "undefined") {
    source = new EventSource(`${PANEL_ORIGIN}/api/realtime?mode=stream`);
    source.addEventListener("sync", (event) => {
      try {
        const parsed = parsePanelInfo(JSON.parse((event as MessageEvent).data));
        if (!closed) {
          onStatus?.(true);
          onUpdate(parsed);
        }
      } catch { /* Ignore malformed SSE payload. */ }
    });
    source.addEventListener("heartbeat", () => {
      if (!closed) onStatus?.(true);
    });
    source.onerror = () => {
      if (!closed) onStatus?.(false);
    };
  } else {
    void poll();
    fallbackTimer = window.setInterval(() => { void poll(); }, 15_000);
  }

  const onVisible = () => {
    if (document.visibilityState === "visible") void poll();
  };
  document.addEventListener("visibilitychange", onVisible);

  return () => {
    closed = true;
    source?.close();
    if (fallbackTimer !== null) window.clearInterval(fallbackTimer);
    document.removeEventListener("visibilitychange", onVisible);
  };
}

export async function submitDesktopPost(input: {
  title: string;
  body: string;
  author?: string;
  category?: "general" | "linux" | "windows" | "help" | "experience";
}): Promise<void> {
  const response = await fetch(`${PANEL_ORIGIN}/api/community`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "X-DistroMigrator-Client": "desktop",
    },
    body: JSON.stringify({
      action: "post",
      title: input.title,
      body: input.body,
      author: input.author?.trim() || "Desktop User",
      category: input.category || "help",
    }),
  });
  const data = await response.json().catch(() => ({})) as { error?: string };
  if (!response.ok) {
    throw new Error(data.error || "Could not send message to DistroMigrator Panel.");
  }
}

export function compareSemver(a: string, b: string): number {
  const pa = a.replace(/^v/, "").split(".").map((n) => Number(n) || 0);
  const pb = b.replace(/^v/, "").split(".").map((n) => Number(n) || 0);
  for (let i = 0; i < 3; i += 1) {
    if ((pa[i] ?? 0) !== (pb[i] ?? 0)) return (pa[i] ?? 0) - (pb[i] ?? 0);
  }
  return 0;
}

export async function openPanelPage(page: keyof typeof panelPaths): Promise<void> {
  const url = `${PANEL_ORIGIN}${panelPaths[page]}`;
  if (isNative) await invoke("open_support_page", { page });
  else window.open(url, "_blank", "noopener,noreferrer");
}
