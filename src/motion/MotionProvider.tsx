import { createContext, useContext, useEffect, useMemo, useState, type ReactNode } from "react";

export type MotionLevel = "full" | "calm" | "off";

type MotionValue = {
  level: MotionLevel;
  setLevel: (level: MotionLevel) => void;
  /** True when the system asks for reduced motion. */
  systemReduced: boolean;
  /** True when motion may run at all. */
  active: boolean;
};

const MotionContext = createContext<MotionValue | null>(null);

const STORAGE_KEY = "distromigrator-motion";

function readStoredLevel(): MotionLevel {
  try {
    const stored = window.localStorage.getItem(STORAGE_KEY);
    if (stored === "full" || stored === "calm" || stored === "off") return stored;
  } catch {
    /* Storage can be blocked. Fall back to full motion. */
  }
  return "full";
}

/** Holds the animation level for the whole app and mirrors it to <html>. */
export function MotionProvider({ children }: { children: ReactNode }) {
  const [level, setLevelState] = useState<MotionLevel>(readStoredLevel);
  const [systemReduced, setSystemReduced] = useState(() =>
    window.matchMedia("(prefers-reduced-motion: reduce)").matches,
  );

  useEffect(() => {
    const query = window.matchMedia("(prefers-reduced-motion: reduce)");
    const onChange = (event: MediaQueryListEvent) => setSystemReduced(event.matches);
    query.addEventListener("change", onChange);
    return () => query.removeEventListener("change", onChange);
  }, []);

  useEffect(() => {
    const root = document.documentElement;
    root.dataset.motion = level;
    root.dataset.motionReduced = systemReduced ? "true" : "false";
  }, [level, systemReduced]);

  const setLevel = (next: MotionLevel) => {
    setLevelState(next);
    try {
      window.localStorage.setItem(STORAGE_KEY, next);
    } catch {
      /* Keep the choice for this session only. */
    }
  };

  const value = useMemo<MotionValue>(
    () => ({
      level,
      setLevel,
      systemReduced,
      active: level !== "off" && !systemReduced,
    }),
    [level, systemReduced],
  );

  return <MotionContext.Provider value={value}>{children}</MotionContext.Provider>;
}

export function useMotion(): MotionValue {
  const value = useContext(MotionContext);
  if (!value) throw new Error("useMotion must be used inside MotionProvider");
  return value;
}
