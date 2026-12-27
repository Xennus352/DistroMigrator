import gsap from "gsap";
import { MotionPathPlugin } from "gsap/MotionPathPlugin";

let registered = false;

/** Register MotionPathPlugin once, on the client. */
export function registerMotion() {
  if (registered || typeof window === "undefined") return;
  gsap.registerPlugin(MotionPathPlugin);
  registered = true;
}

export function prefersReducedMotion() {
  return (
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

type DrawOptions = { duration?: number; stagger?: number; delay?: number };

/**
 * Draw stroke-only SVG shapes in by animating their dash offset.
 * Uses `getTotalLength()` instead of the premium DrawSVG plugin.
 */
export function drawPaths(root: ParentNode, options: DrawOptions = {}) {
  const shapes = Array.from(root.querySelectorAll<SVGGeometryElement>("[data-draw]"));
  if (!shapes.length) return;

  if (prefersReducedMotion()) {
    shapes.forEach((shape) => {
      shape.style.strokeDasharray = "";
      shape.style.strokeDashoffset = "";
    });
    return;
  }

  const { duration = 0.9, stagger = 0.08, delay = 0 } = options;
  shapes.forEach((shape, index) => {
    let length = 0;
    try {
      length = shape.getTotalLength();
    } catch {
      length = 0;
    }
    if (!length) return;
    gsap.set(shape, { strokeDasharray: length, strokeDashoffset: length, opacity: 1 });
    gsap.to(shape, {
      strokeDashoffset: 0,
      duration,
      delay: delay + index * stagger,
      ease: "power2.out",
    });
  });
}

type TravelOptions = { duration?: number; delay?: number; repeat?: number };

/** Move a dot along an SVG path on a loop. */
export function travelAlong(
  path: SVGPathElement | null,
  dot: SVGElement | null,
  options: TravelOptions = {},
): gsap.core.Tween | undefined {
  if (!path || !dot) return undefined;
  if (prefersReducedMotion()) {
    gsap.set(dot, { opacity: 0 });
    return undefined;
  }
  const { duration = 2.8, delay = 0, repeat = -1 } = options;
  return gsap.to(dot, {
    duration,
    delay,
    repeat,
    ease: "none",
    motionPath: { path, align: path },
  });
}

type OrbitOptions = { cx: number; cy: number; duration?: number; delay?: number };

/** Rotate a group around a point so the dot inside it orbits. */
export function orbit(group: SVGElement | null, options: OrbitOptions) {
  if (!group) return;
  if (prefersReducedMotion()) {
    gsap.set(group, { opacity: 0 });
    return;
  }
  const { cx, cy, duration = 16, delay = 0 } = options;
  // Defer until the SVG has a real bounding box; rotating an unlaid-out group
  // makes GSAP compute an Infinity matrix and log a transform warning.
  const start = () => {
    if (group instanceof SVGGraphicsElement) {
      try {
        const box = group.getBBox();
        if (!box.width && !box.height) {
          requestAnimationFrame(start);
          return;
        }
      } catch {
        requestAnimationFrame(start);
        return;
      }
    }
    gsap.to(group, {
      rotation: 360,
      svgOrigin: `${cx} ${cy}`,
      duration,
      delay,
      repeat: -1,
      ease: "none",
    });
  };
  requestAnimationFrame(start);
}

type PulseOptions = { scale?: number; duration?: number; delay?: number };

/** Gently pulse an element forever. Returns the tween so callers can stop it. */
export function pulse(el: Element | null, options: PulseOptions = {}) {
  if (!el || prefersReducedMotion()) return undefined;
  const { scale = 1.12, duration = 1.8, delay = 0 } = options;
  return gsap.to(el, {
    scale,
    duration,
    delay,
    repeat: -1,
    yoyo: true,
    ease: "sine.inOut",
    transformOrigin: "50% 50%",
  });
}
