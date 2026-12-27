import { useLayoutEffect, type RefObject } from "react";
import gsap from "gsap";

export type StaggerOptions = {
  y?: number;
  scale?: number;
  duration?: number;
  stagger?: number;
  ease?: string;
  max?: number;
  deps?: unknown[];
};

/**
 * Stagger a set of elements inside a container on mount (and when `deps` change).
 * Only the first `max` elements are animated so long lists stay snappy.
 */
export function useStaggerIn<T extends HTMLElement | SVGElement>(
  ref: RefObject<T | null>,
  selector: string,
  {
    y = 14,
    scale = 0.98,
    duration = 0.6,
    stagger = 0.06,
    ease = "power3.out",
    max = 12,
    deps = [],
  }: StaggerOptions = {},
) {
  useLayoutEffect(() => {
    const root = ref.current;
    if (!root) return;
    const all = Array.from(root.querySelectorAll<HTMLElement | SVGElement>(selector));
    if (!all.length) return;
    const targets = max > 0 ? all.slice(0, max) : all;
    const rest = all.slice(targets.length);

    if (
      typeof window === "undefined" ||
      window.matchMedia("(prefers-reduced-motion: reduce)").matches
    ) {
      gsap.set(all, { clearProps: "opacity,transform" });
      return;
    }

    const ctx = gsap.context(() => {
      if (rest.length) gsap.set(rest, { opacity: 1, y: 0, scale: 1 });
      gsap.fromTo(
        targets,
        { y, opacity: 0, scale },
        {
          y: 0,
          opacity: 1,
          scale: 1,
          duration,
          stagger,
          ease,
          overwrite: "auto",
          onComplete: () => {
            targets.forEach((target) => {
              target.style.removeProperty("transform");
              target.style.removeProperty("translate");
              target.style.removeProperty("rotate");
              target.style.removeProperty("scale");
            });
          },
        },
      );
    }, root);

    return () => ctx.revert();
    // The dependency list is intentionally built from the caller's keys plus the
    // option values so filter/data changes re-run the stagger.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ref, selector, y, scale, duration, stagger, ease, max, ...deps]);
}
