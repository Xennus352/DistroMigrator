import { useEffect } from "react";
import { useMotion } from "./MotionProvider";
import { setFxLevel } from "./confetti";

/**
 * Keeps the theme crossfade in sync with the motion level and feeds the
 * animation level to one-off effects such as click bursts.
 */
export function MotionRuntimeBridge() {
  const { level, active } = useMotion();

  useEffect(() => {
    setFxLevel(level);
  }, [level]);

  useEffect(() => {
    document.documentElement.classList.toggle("motion-active", active);
  }, [active]);

  return null;
}
