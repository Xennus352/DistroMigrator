import { useEffect, useRef } from "react";
import { PixelMascot } from "../figures/PixelMascot";
import { useMotion } from "./MotionProvider";

const CONTROL_ZONE = [
  ".filter-tabs",
  ".search-field",
  ".table-tools",
  ".package-table",
  ".restore-items",
  ".settings-manager-grid",
  ".settings-requirement-list",
  ".scan-control-panel",
  ".import-panel",
  ".settings-update-panel",
  "button",
  "input",
  "select",
].join(",");

/** A soft pointer halo. It follows the cursor and hides over controls. */
export function CursorCompanion() {
  const hostRef = useRef<HTMLDivElement>(null);
  const { active, level } = useMotion();

  useEffect(() => {
    if (!active) return;
    const host = hostRef.current;
    if (!host) return;
    if (window.matchMedia("(pointer: coarse)").matches) return;

    let targetX = window.innerWidth / 2;
    let targetY = window.innerHeight / 2;
    let x = targetX;
    let y = targetY;
    let frame = 0;
    let hideTimer = 0;

    const draw = () => {
      const drawX = Math.min(Math.max(x, 6), window.innerWidth - 6);
      const drawY = Math.min(Math.max(y, 6), window.innerHeight - 6);
      host.style.transform = `translate3d(${drawX.toFixed(1)}px, ${drawY.toFixed(1)}px, 0)`;
    };

    /* The loop stops as soon as the companion reaches the pointer. */
    const step = () => {
      const dx = targetX - x;
      const dy = targetY - y;
      if (Math.abs(dx) < 0.4 && Math.abs(dy) < 0.4) {
        x = targetX;
        y = targetY;
        draw();
        frame = 0;
        host.dataset.moving = "false";
        return;
      }
      x += dx * 0.16;
      y += dy * 0.16;
      draw();
      frame = window.requestAnimationFrame(step);
    };

    const wake = () => {
      if (!frame) frame = window.requestAnimationFrame(step);
    };

    const onMove = (event: PointerEvent) => {
      targetX = event.clientX;
      targetY = event.clientY;
      const hit =
        event.target instanceof Element && event.target.closest(CONTROL_ZONE);
      const companionHit = document
        .elementFromPoint(targetX, targetY)
        ?.closest(CONTROL_ZONE);
      if (hit || companionHit) {
        host.dataset.active = "false";
        host.dataset.moving = "false";
        return;
      }
      host.dataset.active = "true";
      host.dataset.moving = "true";
      wake();
      window.clearTimeout(hideTimer);
      hideTimer = window.setTimeout(() => {
        host.dataset.active = "false";
      }, 2600);
    };

    const onDown = () => {
      if (host.dataset.active !== "true") return;
      host.classList.remove("is-pulse");
      void host.offsetWidth;
      host.classList.add("is-pulse");
      window.setTimeout(() => host.classList.remove("is-pulse"), 420);
    };

    window.addEventListener("pointermove", onMove, { passive: true });
    window.addEventListener("pointerdown", onDown, { passive: true });
    draw();

    return () => {
      window.clearTimeout(hideTimer);
      if (frame) window.cancelAnimationFrame(frame);
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerdown", onDown);
    };
  }, [active]);

  if (level === "off") return null;

  return (
    <div className="cursor-companion" ref={hostRef} data-active="false" data-moving="false" aria-hidden="true">
      <span className="cursor-companion-ring" />
    </div>
  );
}

/** Mascots that live on the app chrome: a runner, a hanger and a peeker. */
export function MascotLayer() {
  return (
    <div className="mascot-layer" data-amb="section" aria-hidden="true">
      <div className="mascot-runner">
        <PixelMascot variant="cat" size={30} pose="idle" run tint="ink" />
        <span className="mascot-runner-shadow" />
      </div>
      <div className="mascot-peeker">
        <PixelMascot variant="fox" size={42} pose="lean" tint="paper" />
      </div>
      <div className="mascot-doodle-runner">
        <svg viewBox="0 0 120 40" width="120" height="40" className="mascot-dash">
          <path d="M2 20h116" stroke="currentColor" strokeWidth="2" strokeDasharray="7 7" strokeLinecap="round" />
        </svg>
      </div>
    </div>
  );
}

/** A small person that hangs from the sidebar and swings. */
export function SidebarHanger() {
  return (
    <div className="sidebar-hanger" aria-hidden="true">
      <span className="sidebar-hanger-bar" />
      <span className="sidebar-hanger-swing">
        <PixelMascot variant="bat" size={26} pose="lean" tint="smudge" />
      </span>
    </div>
  );
}
