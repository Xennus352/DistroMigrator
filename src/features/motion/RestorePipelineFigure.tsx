const STAGES = [
  { x: 16, label: "BACKUP" },
  { x: 196, label: "MAP" },
  { x: 376, label: "INSTALL" },
];

/** Backup → map → install, as three static paper cards. */
export function RestorePipelineFigure({
  activeStage = 0,
  idle = false,
  success = false,
  phase,
  complete = false,
  className = "",
}: {
  activeStage?: number;
  idle?: boolean;
  success?: boolean;
  phase?: "idle" | "busy" | "done" | "error";
  complete?: boolean;
  className?: string;
}) {
  return (
    <svg
      className={`svg-figure restore-pipeline ${className}`}
      viewBox="0 0 552 116"
      role="presentation"
      aria-hidden="true"
      data-amb="group"
      data-phase={phase ?? (idle ? "idle" : success ? "done" : "busy")}
      data-complete={complete ? "true" : undefined}
      data-idle={idle ? "true" : undefined}
      data-success={success ? "true" : undefined}
    >
      <defs>
        <marker id="pipeline-arrow" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
          <path d="M0 0 L10 5 L0 10 z" fill="var(--accent)" />
        </marker>
      </defs>

      <path className="pipeline-arrow" d="M180 58h10" stroke="var(--accent)" strokeWidth="1.8" markerEnd="url(#pipeline-arrow)" />
      <path className="pipeline-arrow" d="M360 58h10" stroke="var(--accent)" strokeWidth="1.8" markerEnd="url(#pipeline-arrow)" />

      {STAGES.map((stage, index) => {
        const active = index === activeStage;
        return (
          <g key={stage.label} transform={`translate(${stage.x}, 12)`}>
            <g className="pipeline-stage">
            <rect
              width="160"
              height="84"
              rx="10"
              fill={active ? "var(--accent-soft)" : "var(--card)"}
              stroke={active ? "var(--accent)" : "var(--line-strong)"}
              strokeWidth="1.6"
            />
            <circle cx="24" cy="24" r="10" fill="var(--card)" stroke="var(--line-strong)" strokeWidth="1.4" />
            <text x="24" y="28" textAnchor="middle" className="svg-figure-label">{index + 1}</text>
            <text x="42" y="28" className="svg-figure-label">{stage.label}</text>
            <rect x="16" y="46" width="120" height="4" rx="2" fill="var(--line)" />
            <rect x="16" y="57" width="88" height="4" rx="2" fill="var(--line)" />
            </g>
          </g>
        );
      })}
    </svg>
  );
}
