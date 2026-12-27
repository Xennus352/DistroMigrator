import type { CSSProperties } from "react";

/** Stable small hash, so the same card keeps the same rhythm across renders. */
export function seedFrom(text: string): number {
  let value = 7;
  for (let index = 0; index < text.length; index += 1) {
    value = (value * 31 + text.charCodeAt(index)) % 100000;
  }
  return value;
}

export type AmbientOptions = {
  /** Smallest movement, in pixels. */
  min?: number;
  /** Largest movement, in pixels. */
  max?: number;
  /** Shortest loop, in seconds. */
  fastest?: number;
  /** Longest loop, in seconds. */
  slowest?: number;
};

/**
 * Build the CSS variables for one idle loop. Two neighbours with different
 * keys get different amplitudes, durations and delays, so nothing marches in
 * step. The loop itself lives in motion.css.
 */
export function ambientStyle(key: string, options: AmbientOptions = {}): CSSProperties {
  const {
    min = 2,
    max = 4.5,
    fastest = 7,
    slowest = 11.5,
  } = options;
  const seed = seedFrom(key);
  const duration = fastest + ((seed % 1000) / 1000) * (slowest - fastest);
  const delay = -((seed % 870) / 100) * 1.4;
  const amplitude = min + ((seed % 250) / 250) * (max - min);

  return {
    "--amb-dur": `${duration.toFixed(2)}s`,
    "--amb-delay": `${delay.toFixed(2)}s`,
    "--amb-amp": `${amplitude.toFixed(2)}px`,
  } as CSSProperties;
}
