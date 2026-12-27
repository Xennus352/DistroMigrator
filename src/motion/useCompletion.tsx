import { useEffect, useRef, useState } from "react";

function prefersReducedMotion() {
  return (
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

/**
 * Fire a one-shot flag when `token` changes to a new non-null value.
 * The flag turns off after `ms`, so CSS can play the same keyframes again
 * the next time a task completes. No element is re-mounted.
 */
export function useKeyedOneShot(token: number | string | null, ms = 900) {
  const [firing, setFiring] = useState(false);
  const last = useRef<number | string | null>(null);
  const timer = useRef<number | null>(null);

  useEffect(
    () => () => {
      if (timer.current) window.clearTimeout(timer.current);
    },
    [],
  );

  useEffect(() => {
    if (token === null || token === last.current) return;
    last.current = token;
    if (prefersReducedMotion()) return;
    if (timer.current) window.clearTimeout(timer.current);
    setFiring(true);
    timer.current = window.setTimeout(() => {
      setFiring(false);
      timer.current = null;
    }, ms);
  }, [token, ms]);

  return firing;
}

/**
 * Count from 0 to `value` once the task is done. Reduced motion shows the
 * final value at once.
 */
export function useCountUp(value: number, active: boolean, duration = 620) {
  const [shown, setShown] = useState(value);

  useEffect(() => {
    if (!active || prefersReducedMotion() || value === 0) {
      setShown(value);
      return;
    }
    let frame = 0;
    const start = performance.now();
    const step = (now: number) => {
      const ratio = Math.min(1, (now - start) / duration);
      const eased = 1 - Math.pow(1 - ratio, 3);
      setShown(Math.round(value * eased));
      if (ratio < 1) frame = requestAnimationFrame(step);
    };
    frame = requestAnimationFrame(step);
    return () => cancelAnimationFrame(frame);
  }, [value, active, duration]);

  return shown;
}

/** A number that rolls up when the task completes. */
export function CountUp({
  value,
  play = true,
  fallback = "—",
}: {
  value: number;
  play?: boolean;
  fallback?: string;
}) {
  const shown = useCountUp(value, play);
  if (!value) return <>{fallback}</>;
  return <>{shown}</>;
}

/** Small inline success mark. The check strokes in when `on` is true. */
export function CompleteCheck({ on, size = 22 }: { on: boolean; size?: number }) {
  return (
    <svg
      className={`complete-check${on ? " is-firing" : ""}`}
      viewBox="0 0 24 24"
      width={size}
      height={size}
      aria-hidden="true"
    >
      <circle className="complete-ring" cx="12" cy="12" r="9.5" />
      <path className="check-path" d="M7.4 12.4l3.1 3.1 6.1-7.1" />
    </svg>
  );
}
