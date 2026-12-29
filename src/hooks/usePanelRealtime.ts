import { useCallback, useEffect, useRef, useState } from "react";
import { fetchPanelInfo, subscribeToPanel, type PanelInfo } from "../lib/panel";

export type PanelRealtimeState = {
  info: PanelInfo | null;
  connected: boolean;
  error: string | null;
  lastSync: string | null;
  refresh: () => Promise<void>;
};

export function usePanelRealtime(onNewRelease?: (version: string) => void): PanelRealtimeState {
  const [info, setInfo] = useState<PanelInfo | null>(null);
  const [connected, setConnected] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [lastSync, setLastSync] = useState<string | null>(null);
  const lastReleaseRef = useRef<string | null>(null);
  const onNewReleaseRef = useRef(onNewRelease);

  useEffect(() => {
    onNewReleaseRef.current = onNewRelease;
  }, [onNewRelease]);

  const applyInfo = useCallback((next: PanelInfo) => {
    setInfo(next);
    setError(null);
    setLastSync(next.serverTime ?? new Date().toISOString());
    const version = next.release?.version ?? null;
    const autoUpdateAllowed = next.appControl?.autoUpdateEnabled !== false;
    if (version && version !== lastReleaseRef.current) {
      const hadPrevious = lastReleaseRef.current !== null;
      lastReleaseRef.current = version;
      if (hadPrevious && autoUpdateAllowed) {
        onNewReleaseRef.current?.(version);
      }
    }
  }, []);

  const refresh = useCallback(async () => {
    try {
      const next = await fetchPanelInfo();
      setConnected(true);
      applyInfo(next);
    } catch {
      setConnected(false);
      setError("Dashboard news is temporarily unavailable.");
    }
  }, [applyInfo]);

  useEffect(() => {
    return subscribeToPanel(applyInfo, (isLive) => {
      setConnected(isLive);
      if (!isLive) {
        setError((prev) => prev ?? "Reconnecting to DistroMigrator dashboard…");
      }
    });
  }, [applyInfo]);

  return { info, connected, error, lastSync, refresh };
}
