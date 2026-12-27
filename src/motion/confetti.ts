import type { MotionLevel } from "./MotionProvider";

let level: MotionLevel = "full";

export function setFxLevel(next: MotionLevel) {
  level = next;
}

const COLORS = ["--accent", "--ink", "--accent-strong", "--ok"];
const POOL = 24;

let host: HTMLDivElement | null = null;
let sparks: HTMLSpanElement[] = [];
let ring: HTMLSpanElement | null = null;

function reduced() {
  return (
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

function getHost() {
  if (host && host.isConnected) return host;
  host = document.createElement("div");
  host.className = "fx-burst";
  host.setAttribute("aria-hidden", "true");
  document.body.appendChild(host);
  sparks = [];
  ring = null;
  return host;
}

/** Create the spark nodes once, then reuse them for every burst. */
function readySparks(root: HTMLDivElement) {
  while (sparks.length < POOL) {
    const spark = document.createElement("i");
    spark.style.display = "none";
    root.appendChild(spark);
    sparks.push(spark);
  }
  if (!ring) {
    ring = document.createElement("span");
    ring.className = "fx-ring";
    root.appendChild(ring);
  }
}

function moveHost(root: HTMLDivElement, x: number, y: number) {
  root.style.transform = `translate3d(${x.toFixed(1)}px, ${y.toFixed(1)}px, 0)`;
}

/** Throw a short burst of paper sparks from a screen point. */
export function spawnBurst(x: number, y: number, count = 18) {
  if (level === "off" || typeof window === "undefined" || reduced()) return;

  const total = Math.min(POOL, level === "calm" ? Math.ceil(count / 2) : count);
  const root = getHost();
  readySparks(root);
  moveHost(root, x, y);

  const styles = getComputedStyle(document.documentElement);

  for (let index = 0; index < POOL; index += 1) {
    const spark = sparks[index];
    if (index >= total) {
      spark.style.display = "none";
      continue;
    }

    const color = styles.getPropertyValue(COLORS[index % COLORS.length]).trim();
    const size = 4 + Math.random() * 5;
    spark.style.display = "block";
    spark.style.width = `${size}px`;
    spark.style.height = `${size * (0.5 + Math.random())}px`;
    spark.style.background = color || "currentColor";
    spark.style.borderRadius = index % 3 === 0 ? "50%" : "1px";

    const angle = (Math.PI * 2 * index) / total + Math.random() * 0.6;
    const distance = 46 + Math.random() * 96;
    const dx = Math.cos(angle) * distance;
    const dy = Math.sin(angle) * distance - 34;

    spark.getAnimations().forEach((animation) => animation.cancel());
    spark.animate(
      [
        { transform: "translate3d(0,0,0) rotate(0deg)", opacity: 1 },
        {
          transform: `translate3d(${dx}px, ${dy}px, 0) rotate(${180 + Math.random() * 540}deg)`,
          opacity: 1,
          offset: 0.62,
        },
        {
          transform: `translate3d(${dx * 1.18}px, ${dy + 70}px, 0) rotate(${360 + Math.random() * 540}deg)`,
          opacity: 0,
        },
      ],
      {
        duration: 560 + Math.random() * 420,
        easing: "cubic-bezier(0.2, 0.8, 0.3, 1)",
        fill: "forwards",
      },
    );
  }
}

/**
 * A done signal: one ring pop plus a small burst. Uses the same pooled nodes,
 * so a task completion leaves nothing behind.
 */
export function spawnDone(x: number, y: number) {
  if (level === "off" || typeof window === "undefined" || reduced()) return;

  const root = getHost();
  readySparks(root);
  moveHost(root, x, y);

  ring?.getAnimations().forEach((animation) => animation.cancel());
  ring?.animate(
    [
      { transform: "scale(0.25)", opacity: 0.85, borderWidth: "3px" },
      { transform: "scale(1.55)", opacity: 0.35, borderWidth: "1px", offset: 0.55 },
      { transform: "scale(2.3)", opacity: 0, borderWidth: "0.5px" },
    ],
    { duration: 720, easing: "cubic-bezier(0.2, 0.8, 0.3, 1)", fill: "forwards" },
  );

  spawnBurst(x, y, 22);
}

/** Remove the pooled host from the page. */
export function disposeBurst() {
  host?.remove();
  host = null;
  sparks = [];
  ring = null;
}
