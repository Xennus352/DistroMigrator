import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

const isNative = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export interface SystemDetails {
  hostname: string;
  username: string;
  os: string;
  osVersion: string;
  kernel: string;
  arch: string;
  cpu: string;
  cpuCores: number;
  cpuThreads: number;
  cpuFreq: string;
  memoryTotal: string;
  memoryUsed: string;
  memoryPercent: number;
  shell: string;
  shellVersion: string;
  uptime: string;
}

export function useSystemInfo() {
  const [info, setInfo] = useState<SystemDetails | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let mounted = true;
    (async () => {
      try {
        if (!isNative) {
          if (mounted) {
            setInfo({
              hostname: "preview-host",
              username: "preview-user",
              os: "Linux",
              osVersion: "rolling",
              kernel: "6.12.0",
              arch: "x86_64",
              cpu: "Preview CPU",
              cpuCores: 4,
              cpuThreads: 8,
              cpuFreq: "3.20 GHz",
              memoryTotal: "16.00 GiB",
              memoryUsed: "8.00 GiB",
              memoryPercent: 50,
              shell: "bash",
              shellVersion: "5.3.20",
              uptime: "2h 30m",
            });
          }
          return;
        }
        const data = await invoke<SystemDetails>("get_system_details_command");
        if (mounted) setInfo(data);
      } catch (e) {
        console.error("Failed to get system details:", e);
      } finally {
        if (mounted) setLoading(false);
      }
    })();
    return () => { mounted = false; };
  }, []);

  return { info, loading };
}