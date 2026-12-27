import { useCallback, useEffect, useRef, useState } from "react";
import { checkRequirements, installRequirement, isNative } from "../lib/tauri";
import type { RequirementInfo, RequirementInstallResult } from "../types";

const AUTO_KEY = "distromigrator-auto-requirements";
const ATTEMPT_KEY = "distromigrator-requirements-auto-attempted";

export type RequirementEvent = {
  kind: "info" | "success" | "error";
  message: string;
};

function readAutoPreference() {
  try {
    return localStorage.getItem(AUTO_KEY) === "true";
  } catch {
    return false;
  }
}

export function useRequirements(onEvent?: (event: RequirementEvent) => void) {
  const [requirements, setRequirements] = useState<RequirementInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [installing, setInstalling] = useState<string | null>(null);
  const [installingAll, setInstallingAll] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [lastResult, setLastResult] = useState<RequirementInstallResult | null>(null);
  const [autoInstall, setAutoInstallState] = useState(readAutoPreference);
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

  const setAutoInstall = useCallback((value: boolean) => {
    setAutoInstallState(value);
    try {
      localStorage.setItem(AUTO_KEY, String(value));
    } catch {
      // The preference is still applied for this session.
    }
  }, []);

  useEffect(() => {
    if (started.current) return;
    started.current = true;

    (async () => {
      const list = await refresh();
      if (!isNative || !autoInstall) return;

      let alreadyAttempted = false;
      try {
        alreadyAttempted = localStorage.getItem(ATTEMPT_KEY) === "1";
      } catch {
        // Treat storage failures as a first attempt.
      }
      if (alreadyAttempted) return;

      const automatic = list.filter(
        (requirement) => !requirement.installed && requirement.installable && requirement.autoInstall,
      );
      if (!automatic.length) return;

      try {
        localStorage.setItem(ATTEMPT_KEY, "1");
      } catch {
        // The attempt still runs; it just may run again next launch.
      }

      eventRef.current?.({
        kind: "info",
        message: `Installing ${automatic.length} missing requirement${automatic.length === 1 ? "" : "s"} automatically…`,
      });
      for (const requirement of automatic) {
        await installOne(requirement.id);
      }
    })();
  }, [autoInstall, installOne, refresh]);

  return {
    requirements,
    loading,
    installing,
    installingAll,
    error,
    lastResult,
    autoInstall,
    setAutoInstall,
    refresh,
    installOne,
    installAll,
  };
}

export type RequirementsState = ReturnType<typeof useRequirements>;
