import { Bubble, Doodle, Person } from "../figures/Figure";

type Variant = "splash" | "home";

function Machine({ kind, label, os }: { kind: "source" | "target"; label: string; os: string }) {
  return (
    <div className={`mig-machine mig-machine-${kind}`}>
      <div className="mig-machine-body">
        <div className="mig-machine-screen">
          <div className="mig-machine-row">
            <span className="mig-waddle">
              <Person size={24} hat="beanie" tint="paper" delay={0.2} />
            </span>
            <div className="mig-machine-lines" aria-hidden="true">
              <span />
              <span />
            </div>
          </div>
          <div className="mig-machine-tags">
            <span>{os}</span>
            <span className="mig-machine-label">{label}</span>
          </div>
        </div>
      </div>
      <div className="mig-machine-stand" aria-hidden="true" />
      <div className="mig-machine-base" aria-hidden="true" />
    </div>
  );
}

/**
 * Source machine → Markdown backup → target machine.
 * Shape and motion come from the original website hero drawing: a bobbing
 * backup.md sheet, a pulsing shadow, two machines, a carrier with a bubble,
 * waddling and wobbling ink, a dashed ground line and a faint grid.
 * Used by the splash intro and the Overview figure.
 */
export function MigrationScene({
  variant = "splash",
  className = "",
  animate = true,
}: {
  variant?: Variant;
  className?: string;
  animate?: boolean;
}) {
  return (
    <div
      className={`mig-hero mig-hero-${variant} ${animate ? "" : "is-paused"} ${className}`.trim()}
      aria-hidden="true"
    >
      <div className="mig-hero-grid" />
      <div className="mig-hero-glow" />
      <div className="mig-hero-ground" />

      <div className="mig-hero-doc">
        <div className="mig-hero-bob">
          <div className="mig-boil">
            <Doodle kind="doc" className="mig-hero-doodle" />
          </div>
        </div>
        <span className="mig-hero-tag">backup.md</span>
        <div className="mig-hero-shadow" />
      </div>

      <Machine kind="source" label="source" os="Windows" />
      <span className="mig-hero-caption mig-hero-scan">scan</span>
      <Machine kind="target" label="target" os="Linux" />
      <span className="mig-hero-caption mig-hero-install">install</span>

      <div className="mig-hero-carrier">
        <Bubble tail="center" className="mig-hero-bubble">
          review the plan
        </Bubble>
        <span className="mig-hero-carrier-person mig-waddle mig-boil">
          <Person size={38} hat="cap" tint="accent" accessory="crate" delay={0.15} />
        </span>
      </div>

      <span className="mig-hero-move">
        <Doodle kind="arrow" size={22} className="mig-hero-move-arrow" />
        you move the file
      </span>
    </div>
  );
}
