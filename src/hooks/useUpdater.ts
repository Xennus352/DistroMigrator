import { useCallback, useEffect, useRef, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { isNative } from "../lib/tauri";

export type UpdateInfo = { version: string; notes?: string | null };
type Progress = { downloaded: number; total?: number | null };
export type UpdateStatus =
  | "idle"
  | "checking"
  | "current"
  | "unavailable"
  | "available"
  | "downloading"
  | "installing"
  | "ready"
  | "error";

export function useUpdater(onAvailable: (version: string) => void) {
  const onAvailableRef = useRef(onAvailable);
  onAvailableRef.current = onAvailable;
  const [version, setVersion] = useState("Preview");
  const [update, setUpdate] = useState<UpdateInfo | null>(null);
  const [status, setStatus] = useState<UpdateStatus>("idle");
  const [percent, setPercent] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [dismissedVersion, setDismissedVersion] = useState<string | null>(null);

  const check = useCallback(async (quiet = false) => {
    if (!isNative) { setStatus("current"); return; }
    setStatus("checking");
    setError(null);
    try {
      const found = await invoke<UpdateInfo | null>("check_for_update");
      setUpdate(found);
      setStatus(found ? "available" : "current");
      if (found) {
        setDismissedVersion((prev) => (prev === found.version ? (quiet ? prev : null) : null));
        if (quiet) onAvailableRef.current(found.version);
      }
    } catch (cause) {
      const message = cause instanceof Error ? cause.message : String(cause);
      if (message === "UPDATE_FEED_UNAVAILABLE") {
        setStatus("unavailable");
        setError(null);
      } else {
        setStatus("error");
        setError(message);
      }
    }
  }, []);

  useEffect(() => {
    if (!isNative) return;
    void getVersion().then(setVersion).catch(() => {});
    const timer = window.setTimeout(() => void check(true), 2400);
    return () => window.clearTimeout(timer);
  }, [check]);

  const download = useCallback(async (autoRestart = false) => {
    if (!update || status === "downloading" || status === "installing") return;
    setStatus("downloading");
    setPercent(0);
    setError(null);
    let unlisten: (() => void) | undefined;
    try {
      unlisten = await listen<Progress>("update-download-progress", (event) => {
        const { downloaded, total } = event.payload;
        setPercent(total && total > 0 ? Math.min(100, Math.round((downloaded / total) * 100)) : null);
      });
      await invoke("download_update");
      setPercent(100);
      if (autoRestart) {
        setStatus("installing");
        await invoke("restart_to_update");
      } else {
        setStatus("ready");
      }
    } catch (cause) {
      setStatus("error");
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      unlisten?.();
    }
  }, [update, status]);

  const downloadAndRestart = useCallback(async () => {
    await download(true);
  }, [download]);

  const restart = useCallback(async () => {
    setStatus("installing");
    try {
      await invoke("restart_to_update");
    } catch (cause) {
      setStatus("error");
      setError(cause instanceof Error ? cause.message : String(cause));
    }
  }, []);

  const dismissModal = useCallback(() => {
    if (status === "downloading" || status === "installing") return;
    if (update?.version) setDismissedVersion(update.version);
  }, [status, update]);

  const modalVisible = Boolean(
    update &&
    (status === "available" || status === "downloading" || status === "installing" || status === "ready") &&
    dismissedVersion !== update.version
  );

  return {
    version,
    update,
    status,
    percent,
    error,
    modalVisible,
    check,
    download: () => download(false),
    downloadAndRestart,
    restart,
    dismissModal,
  };
}
