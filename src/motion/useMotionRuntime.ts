import { useEffect } from "react";
import gsap from "gsap";
import { spawnBurst } from "./confetti";

type TiltTarget = HTMLElement;

function clamp(value: number, min: number, max: number) {
  return Math.min(max, Math.max(min, value));
}

/**
 * Shared pointer runtime for tilt, magnetic pull, and figure eye direction.
 * Layout reads happen at most once per frame, and only for a small set of
 * visible figures. The whole loop sleeps when the window is hidden.
 */
export function useMotionRuntime(enabled: boolean) {
  useEffect(() => {
    if (!enabled) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    const root = document.documentElement;
    const scroller = document.querySelector<HTMLElement>(".app-content-scroll");

    let tiltTarget: TiltTarget | null = null;
    let magnetTarget: HTMLElement | null = null;
    let tiltRect: DOMRect | null = null;
    let magnetRect: DOMRect | null = null;
    let people: HTMLElement[] = [];
    const lastLook = new WeakMap<HTMLElement, { x: number; y: number }>();
    /* Figure rects are read at most every 250ms, not on every pointer frame. */
    const peopleRects = new Map<HTMLElement, DOMRect>();
    let rectsAt = 0;
    let lastX = -9999;
    let lastY = -9999;
    let frame = 0;
    let peopleTimer = 0;
    let ambientFrame = 0;
    let ambientObserver: IntersectionObserver | null = null;
    const ambientSeen = new WeakSet<Element>();

    const clearTilt = () => {
      if (tiltTarget) {
        tiltTarget.style.removeProperty("--rx");
        tiltTarget.style.removeProperty("--ry");
        tiltTarget.style.removeProperty("will-change");
      }
      tiltTarget = null;
      tiltRect = null;
    };

    const clearMagnet = () => {
      if (magnetTarget) {
        magnetTarget.style.removeProperty("--mag-x");
        magnetTarget.style.removeProperty("--mag-y");
      }
      magnetTarget = null;
      magnetRect = null;
    };

    const paint = () => {
      frame = 0;

      if (tiltTarget?.isConnected && tiltRect) {
        const px = (lastX - tiltRect.left) / tiltRect.width - 0.5;
        const py = (lastY - tiltRect.top) / tiltRect.height - 0.5;
        tiltTarget.style.setProperty("--ry", `${clamp(px * 9, -7, 7).toFixed(2)}deg`);
        tiltTarget.style.setProperty("--rx", `${clamp(-py * 9, -7, 7).toFixed(2)}deg`);
      }

      if (magnetTarget?.isConnected && magnetRect) {
        const offsetX = clamp((lastX - (magnetRect.left + magnetRect.width / 2)) * 0.28, -14, 14);
        const offsetY = clamp((lastY - (magnetRect.top + magnetRect.height / 2)) * 0.28, -14, 14);
        magnetTarget.style.setProperty("--mag-x", `${offsetX.toFixed(1)}px`);
        magnetTarget.style.setProperty("--mag-y", `${offsetY.toFixed(1)}px`);
      }

      if (lastX < -999) return;
      if (performance.now() - rectsAt > 250) refreshPeopleRects();
      for (const person of people) {
        if (!person.isConnected) continue;
        const rect = peopleRects.get(person);
        if (!rect) continue;
        if (rect.bottom < -40 || rect.top > window.innerHeight + 40) continue;
        const centerX = rect.left + rect.width / 2;
        const centerY = rect.top + rect.height * 0.22;
        const lookX = clamp((lastX - centerX) / 140, -1, 1);
        const lookY = clamp((lastY - centerY) / 180, -1, 1);
        const before = lastLook.get(person);
        /* Dead zone: tiny pointer moves do not rewrite the same styles. */
        if (before && Math.abs(before.x - lookX) < 0.06 && Math.abs(before.y - lookY) < 0.06) continue;
        lastLook.set(person, { x: lookX, y: lookY });
        person.style.setProperty("--look-x", `${(lookX * 1.8).toFixed(2)}px`);
        person.style.setProperty("--look-y", `${(lookY * 1.3).toFixed(2)}px`);
        person.style.setProperty("--head-tilt", `${(lookX * 5).toFixed(2)}deg`);
      }
    };

    const schedule = () => {
      if (frame) return;
      frame = window.requestAnimationFrame(paint);
    };

    const refreshPeopleRects = () => {
      rectsAt = performance.now();
      for (const person of people) {
        if (person.isConnected) peopleRects.set(person, person.getBoundingClientRect());
      }
    };

    const cachePeople = () => {
      people = Array.from(
        document.querySelectorAll<HTMLElement>(".figure-person[data-look]"),
      ).slice(0, 8);
      peopleRects.clear();
      refreshPeopleRects();
    };

    const markAmbientSections = () => {
      document.querySelectorAll<Element>(".view-stack > *").forEach((element) => {
        if (!element.hasAttribute("data-amb")) element.setAttribute("data-amb", "section");
      });
    };

    const observeAmbient = () => {
      if (!ambientObserver) return;
      document.querySelectorAll<Element>("[data-amb]").forEach((element) => {
        if (ambientSeen.has(element)) return;
        ambientSeen.add(element);
        ambientObserver?.observe(element);
      });
    };

    const refreshTargetRects = () => {
      if (tiltTarget?.isConnected) tiltRect = tiltTarget.getBoundingClientRect();
      if (magnetTarget?.isConnected) magnetRect = magnetTarget.getBoundingClientRect();
    };

    const setTilt = (next: TiltTarget | null) => {
      if (tiltTarget === next) return;
      clearTilt();
      tiltTarget = next;
      if (next) {
        tiltRect = next.getBoundingClientRect();
        next.style.setProperty("will-change", "transform");
      }
    };

    const setMagnet = (next: HTMLElement | null) => {
      if (magnetTarget === next) return;
      clearMagnet();
      magnetTarget = next;
      if (next) magnetRect = next.getBoundingClientRect();
    };

    const onPointerOver = (event: PointerEvent) => {
      const element = event.target instanceof Element ? event.target : null;
      setTilt(element?.closest<HTMLElement>("[data-tilt]") ?? null);
      setMagnet(element?.closest<HTMLElement>("[data-magnet]") ?? null);
    };

    const onPointerOut = (event: PointerEvent) => {
      const next = event.relatedTarget;
      if (!(next instanceof Node)) {
        clearTilt();
        clearMagnet();
        return;
      }
      if (tiltTarget && !tiltTarget.contains(next)) clearTilt();
      if (magnetTarget && !magnetTarget.contains(next)) clearMagnet();
    };

    const onPointerMove = (event: PointerEvent) => {
      lastX = event.clientX;
      lastY = event.clientY;
      schedule();
    };

    const onPointerLeave = () => {
      lastX = -9999;
      lastY = -9999;
      clearTilt();
      clearMagnet();
    };

    const onScroll = () => {
      refreshTargetRects();
      refreshPeopleRects();
      schedule();
    };

    const onResize = () => {
      refreshTargetRects();
      cachePeople();
      schedule();
    };

    const pauseAll = () => {
      root.dataset.appHidden = "true";
      if (frame) {
        window.cancelAnimationFrame(frame);
        frame = 0;
      }
      gsap.ticker.sleep();
    };

    const resumeAll = () => {
      if (document.visibilityState === "hidden") return;
      delete root.dataset.appHidden;
      gsap.ticker.wake();
      cachePeople();
      observeAmbient();
      schedule();
    };

    /* A blurred window is unseen work. Pause, then resume on focus. */
    const onWindowBlur = () => pauseAll();
    const onWindowFocus = () => resumeAll();

    const onVisibility = () => {
      if (document.visibilityState === "hidden") pauseAll();
      else resumeAll();
    };

    const onPointerDown = (event: PointerEvent) => {
      const element = event.target instanceof Element ? event.target : null;
      const hit = element?.closest<HTMLElement>("button, .button");
      if (!hit || hit.hasAttribute("disabled")) return;
      if (hit.closest(".filter-tabs, .package-table, .restore-items, .tool-list, .settings-manager-grid, .settings-requirement-list")) {
        return;
      }
      spawnBurst(event.clientX, event.clientY, 10);
    };

    const observer = new MutationObserver(() => {
      if (!ambientFrame) {
        ambientFrame = window.requestAnimationFrame(() => {
          ambientFrame = 0;
          markAmbientSections();
          observeAmbient();
        });
      }
      window.clearTimeout(peopleTimer);
      peopleTimer = window.setTimeout(() => {
        cachePeople();
        markAmbientSections();
        observeAmbient();
      }, 200);
    });

    if ("IntersectionObserver" in window) {
      ambientObserver = new IntersectionObserver((entries) => {
        for (const entry of entries) {
          entry.target.classList.toggle("is-live", entry.isIntersecting);
        }
      }, { root: null, rootMargin: "160px 0px", threshold: 0.01 });
    } else {
      document.querySelectorAll<Element>("[data-amb]").forEach((element) => {
        element.classList.add("is-live");
      });
    }

    cachePeople();
    markAmbientSections();
    observeAmbient();
    observer.observe(document.body, { childList: true, subtree: true });
    window.addEventListener("pointerover", onPointerOver, { passive: true });
    window.addEventListener("pointerout", onPointerOut, { passive: true });
    window.addEventListener("pointermove", onPointerMove, { passive: true });
    window.addEventListener("pointerdown", onPointerDown, { passive: true });
    window.addEventListener("resize", onResize, { passive: true });
    window.addEventListener("blur", onWindowBlur);
    window.addEventListener("focus", onWindowFocus);
    document.addEventListener("pointerleave", onPointerLeave);
    document.addEventListener("visibilitychange", onVisibility);
    /* Tell CSS that a native scroll timeline is available. */
    root.dataset.scrollTl =
      typeof CSS !== "undefined" && CSS.supports("animation-timeline: view()")
        ? "true"
        : "false";
    scroller?.addEventListener("scroll", onScroll, { passive: true });
    onVisibility();

    return () => {
      observer.disconnect();
      ambientObserver?.disconnect();
      window.clearTimeout(peopleTimer);
      if (ambientFrame) window.cancelAnimationFrame(ambientFrame);
      if (frame) window.cancelAnimationFrame(frame);
      clearTilt();
      clearMagnet();
      delete root.dataset.appHidden;
      delete root.dataset.scrollTl;
      gsap.ticker.wake();
      window.removeEventListener("pointerover", onPointerOver);
      window.removeEventListener("pointerout", onPointerOut);
      window.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("pointerdown", onPointerDown);
      window.removeEventListener("resize", onResize);
      window.removeEventListener("blur", onWindowBlur);
      window.removeEventListener("focus", onWindowFocus);
      document.removeEventListener("pointerleave", onPointerLeave);
      document.removeEventListener("visibilitychange", onVisibility);
      scroller?.removeEventListener("scroll", onScroll);
    };
  }, [enabled]);
}
