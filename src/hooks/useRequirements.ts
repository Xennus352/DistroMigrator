import { useCallback, useEffect, useRef, useState } from "react";
import { checkRequirements, installRequirement, isNative } from "../lib/tauri";
import type { RequirementInfo, RequirementInstallResult } from "../types";

export type RequirementEvent = {
  kind: "info" | "success" | "error";
  message: string;
};

export function useRequirements(onEvent?: (event: RequirementEvent) => void) {
  const [requirements, setRequirements] = useState<RequirementInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [installing, setInstalling] = useState<string | null>(null);
  const [installingAll, setInstallingAll] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [lastResult, setLastResult] = useState<RequirementInstallResult | null>(null);
  const started = useRef(false);
  const eventRef = useRef(onEvent);
  eventRef.current = onEvent;

  const refresh = useCallback(async () => {
    if (!isNative) {
      setLoading(false);
      return [];
    }

    setLoading(true);
    try {
      const list = await checkRequirements();
      setRequirements(list);
      setError(null);
      return list;
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
      return [];
    } finally {
      setLoading(false);
    }
  }, []);

  const installOne = useCallback(
    async (id: string) => {
      setInstalling(id);
      setError(null);
      try {
        const outcome = await installRequirement(id);
        setLastResult(outcome);
        eventRef.current?.({
          kind: outcome.success ? "success" : "error",
          message: outcome.message,
        });
        await refresh();
        return outcome;
      } catch (cause) {
        const message = cause instanceof Error ? cause.message : String(cause);
        setError(message);
        eventRef.current?.({ kind: "error", message });
        return null;
      } finally {
        setInstalling(null);
      }
    },
    [refresh],
  );

  const installAll = useCallback(async () => {
    setInstallingAll(true);
    try {
      const missing = requirements.filter((requirement) => !requirement.installed && requirement.installable);
      for (const requirement of missing) {
        await installOne(requirement.id);
      }
      await refresh();
    } finally {
      setInstallingAll(false);
    }
  }, [requirements, installOne, refresh]);

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    void refresh();
  }, [refresh]);

  return {
    requirements,
    loading,
    installing,
    installingAll,
    error,
    lastResult,
    refresh,
    installOne,
    installAll,
  };
}

export type RequirementsState = ReturnType<typeof useRequirements>;
