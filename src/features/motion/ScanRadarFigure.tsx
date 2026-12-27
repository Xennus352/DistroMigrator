/** A radar dial with an animated sweep, rings and pinging blips. */
export function ScanRadarFigure({
  scanning = false,
  idle = false,
  phase,
  className = "",
}: {
  scanning?: boolean;
  idle?: boolean;
  phase?: "idle" | "busy" | "done" | "error";
  className?: string;
}) {
  return (
    <svg
      className={`svg-figure scan-radar ${className}`}
      viewBox="0 0 220 220"
      role="presentation"
      aria-hidden="true"
      data-amb="group"
      data-phase={phase ?? (scanning ? "busy" : idle ? "idle" : "done")}
      data-scanning={scanning ? "true" : undefined}
      data-idle={idle ? "true" : undefined}
    >
      <g className="radar-rings">
        <circle cx="110" cy="110" r="92" fill="none" stroke="var(--line)" strokeWidth="1.4" />
        <circle cx="110" cy="110" r="64" fill="none" stroke="var(--line)" strokeWidth="1.2" />
        <circle cx="110" cy="110" r="36" fill="none" stroke="var(--line)" strokeWidth="1.2" />
        <line x1="18" y1="110" x2="202" y2="110" stroke="var(--line)" strokeWidth="1" />
        <line x1="110" y1="18" x2="110" y2="202" stroke="var(--line)" strokeWidth="1" />
      </g>

      <g className="radar-sweep">
        <path d="M110 110 L110 20 A90 90 0 0 1 176 47 Z" fill="var(--accent)" opacity="0.14" />
        <path d="M110 110 L110 20" stroke="var(--accent)" strokeWidth="1.6" />
      </g>

      <circle cx="110" cy="110" r="4.5" fill="var(--accent)" />
      <circle className="radar-blip" cx="72" cy="78" r="4" fill="var(--ink)" />
      <circle className="radar-blip" cx="148" cy="88" r="5" fill="var(--accent)" />
      <circle className="radar-blip" cx="124" cy="146" r="3.5" fill="var(--ink)" opacity="0.6" />
    </svg>
  );
}
