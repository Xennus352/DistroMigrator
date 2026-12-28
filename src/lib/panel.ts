import { invoke } from "@tauri-apps/api/core";
import { isNative } from "./tauri";

export const PANEL_ORIGIN = "https://distro-migrator.vercel.app";
const panelPaths = {
  releases: "/downloads",
  guides: "/docs",
  community: "/forum",
} as const;

export type PanelInfo = {
  release: { version: string; channel: "stable" | "development"; publishedAt: string | null } | null;
  message: { title: string; intro: string } | null;
  managedDownloadCount: number;
  contentAvailable: boolean;
};

export async function fetchPanelInfo(signal?: AbortSignal): Promise<PanelInfo> {
  const response = await fetch(`${PANEL_ORIGIN}/api/desktop`, { signal });
  if (!response.ok) throw new Error("The dashboard is unavailable.");
  const data: unknown = await response.json();
  if (!data || typeof data !== "object") throw new Error("The dashboard returned invalid data.");
  const value = data as Record<string, unknown>;
  const rawRelease = value.release && typeof value.release === "object" ? value.release as Record<string, unknown> : null;
  const rawMessage = value.message && typeof value.message === "object" ? value.message as Record<string, unknown> : null;
  const release: PanelInfo["release"] = rawRelease && /^\d+\.\d+\.\d+$/.test(String(rawRelease.version)) && (rawRelease.channel === "stable" || rawRelease.channel === "development") ? {
    version: String(rawRelease.version),
    channel: rawRelease.channel,
    publishedAt: typeof rawRelease.publishedAt === "string" ? rawRelease.publishedAt : null,
  } : null;
  const message = rawMessage && typeof rawMessage.title === "string" ? {
    title: rawMessage.title.slice(0, 160),
    intro: typeof rawMessage.intro === "string" ? rawMessage.intro.slice(0, 500) : "",
  } : null;
  const managedDownloadCount = typeof value.managedDownloadCount === "number" && Number.isSafeInteger(value.managedDownloadCount)
    ? Math.max(0, value.managedDownloadCount) : 0;
  return { release, message, managedDownloadCount, contentAvailable: value.contentAvailable === true };
}

export async function openPanelPage(page: keyof typeof panelPaths): Promise<void> {
  const url = `${PANEL_ORIGIN}${panelPaths[page]}`;
  if (isNative) await invoke("open_support_page", { page });
  else window.open(url, "_blank", "noopener,noreferrer");
}
