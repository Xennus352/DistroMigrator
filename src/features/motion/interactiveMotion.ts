import gsap from "gsap";

export function prefersReducedMotion() {
  return (
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

export function hoverLift(
  el: Element | null,
  { scale = 1.04, y = -3, duration = 0.28 }: { scale?: number; y?: number; duration?: number } = {},
) {
  if (!el || prefersReducedMotion()) return undefined;
  return gsap.to(el, {
    scale,
    y,
    duration,
    ease: "power2.out",
    overwrite: "auto",
    transformOrigin: "50% 50%",
  });
}

export function hoverReset(
  el: Element | null,
  { duration = 0.32 }: { duration?: number } = {},
) {
  if (!el || prefersReducedMotion()) return undefined;
  gsap.killTweensOf(el);
  return gsap.to(el, {
    scale: 1,
    x: 0,
    y: 0,
    rotation: 0,
    duration,
    ease: "power3.out",
    overwrite: "auto",
    clearProps: "transform",
  });
}

export function pressBounce(el: Element | null) {
  if (!el || prefersReducedMotion()) return undefined;
  const tl = gsap.timeline();
  tl.to(el, { scale: 0.94, duration: 0.1, ease: "power2.in", overwrite: true })
    .to(el, { scale: 1, duration: 0.32, ease: "back.out(2.2)", overwrite: true });
  return tl;
}

export function additivePulse(el: Element | null, { scale = 1.12, duration = 0.45 }: { scale?: number; duration?: number } = {}) {
  if (!el || prefersReducedMotion()) return undefined;
  return gsap.fromTo(
    el,
    { scale: 1 },
    {
      scale,
      duration: duration / 2,
      yoyo: true,
      repeat: 1,
      ease: "power2.out",
      overwrite: "auto",
      transformOrigin: "50% 50%",
      onComplete: () => {
        gsap.set(el, { clearProps: "transform" });
      },
    },
  );
}

export function parallaxLayer(root: Element | null, event: { clientX: number; clientY: number }, strength = 4) {
  if (!root || prefersReducedMotion()) return;
  const rect = (root as HTMLElement).getBoundingClientRect();
  const cx = rect.left + rect.width / 2;
  const cy = rect.top + rect.height / 2;
  const dx = ((event.clientX - cx) / rect.width) * strength;
  const dy = ((event.clientY - cy) / rect.height) * strength;
  gsap.to(root, {
    x: dx,
    y: dy,
    duration: 0.4,
    ease: "power2.out",
    overwrite: "auto",
  });
}

export function parallaxReset(root: Element | null) {
  if (!root || prefersReducedMotion()) return;
  gsap.to(root, { x: 0, y: 0, duration: 0.5, ease: "power3.out", overwrite: "auto", clearProps: "transform" });
}

export function ripple(container: Element | null, x: number, y: number, color = "var(--cyan)") {
  if (!container || prefersReducedMotion()) return;
  const circle = document.createElement("span");
  circle.className = "motion-ripple";
  circle.style.left = `${x}px`;
  circle.style.top = `${y}px`;
  circle.style.setProperty("--ripple-color", color);
  (container as HTMLElement).appendChild(circle);
  gsap.fromTo(
    circle,
    { scale: 0, opacity: 0.55 },
    {
      scale: 4,
      opacity: 0,
      duration: 0.7,
      ease: "power2.out",
      onComplete: () => circle.remove(),
    },
  );
}
