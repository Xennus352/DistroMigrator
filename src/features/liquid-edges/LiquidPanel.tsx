import type { ReactNode } from "react";

type Accent = "cyan" | "mint" | "violet" | "rose";

type LiquidPanelProps = {
  children: ReactNode;
  className?: string;
  innerClassName?: string;
  accent?: Accent;
  elevated?: boolean;
  /** Kept for the existing call sites; press feedback is CSS-only now. */
  pressable?: boolean;
  /** Turn off the pointer tilt for very large surfaces. */
  tilt?: boolean;
};

/**
 * A paper card with an ink outline. The name and props stay the same as the
 * old liquid panel so the feature views do not need new imports.
 * The outer section is static; the inner div carries the pointer tilt, so
 * the two layers never cancel each other.
 */
export function LiquidPanel({
  children,
  className = "",
  innerClassName = "",
  accent = "cyan",
  elevated = false,
  pressable = true,
  tilt = true,
}: LiquidPanelProps) {
  return (
    <section
      className={`liquid-panel liquid-${accent} ${elevated ? "is-elevated" : ""} ${pressable ? "is-pressable" : ""} ${className}`}
      data-panel
      data-panel-accent={accent}
    >
      {/* Static shadow layer. Only its opacity moves, so the shadow never repaints. */}
      {tilt && <span className="panel-depth" aria-hidden="true" />}
      <div
        className={`liquid-panel-inner ${innerClassName}`}
        data-panel-inner
        data-int="panel"
        {...(tilt ? { "data-tilt": "panel" } : {})}
      >
        {children}
      </div>
    </section>
  );
}

export function LiquidCard({
  children,
  className = "",
  accent = "cyan",
}: {
  children: ReactNode;
  className?: string;
  accent?: Accent;
}) {
  return (
    <LiquidPanel className={`liquid-card ${className}`} accent={accent}>
      {children}
    </LiquidPanel>
  );
}
