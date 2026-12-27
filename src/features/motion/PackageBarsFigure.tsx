export type PackageBar = { label: string; value: number };

/** Per-manager package counts as bars. Static; no per-frame work. */
export function PackageBarsFigure({
  data,
  phase,
  className = "",
}: {
  data: PackageBar[];
  phase?: "idle" | "busy" | "done" | "error";
  className?: string;
}) {
  const width = 320;
  const height = 86;
  const baseline = 68;
  const max = Math.max(1, ...data.map((item) => item.value));
  const slot = (width - 40) / Math.max(1, data.length);
  const barWidth = data.length ? Math.min(30, slot * 0.55) : 0;

  return (
    <svg
      className={`svg-figure package-bars ${className}`}
      viewBox={`0 0 ${width} ${height}`}
      role="presentation"
      aria-hidden="true"
      data-amb="group"
      data-phase={phase ?? (data.length ? "done" : "idle")}
    >
      <line x1="12" y1={baseline} x2={width - 12} y2={baseline} stroke="var(--line)" strokeWidth="1.3" />

      {data.map((item, index) => {
        const barHeight = Math.max(4, (item.value / max) * 48);
        const x = 20 + index * slot + slot / 2 - barWidth / 2;
        return (
          <g key={item.label}>
            <rect
              className="bar"
              style={{ animationDelay: `${(-0.45 * index).toFixed(2)}s` }}
              x={x}
              y={baseline - barHeight}
              width={barWidth}
              height={barHeight}
              rx="3"
              fill={index % 2 === 0 ? "var(--accent)" : "var(--ink)"}
              opacity="0.85"
            />
            <text x={x + barWidth / 2} y={baseline - barHeight - 4} textAnchor="middle" className="svg-figure-label">
              {item.value}
            </text>
            <text x={x + barWidth / 2} y={baseline + 11} textAnchor="middle" className="svg-figure-label">
              {item.label}
            </text>
          </g>
        );
      })}

      {!data.length && (
        <>
          {[0, 1, 2].map((index) => {
            const bw = 24;
            const part = (width - 40) / 3;
            const x = 20 + index * part + part / 2 - bw / 2;
            return (
              <rect
                key={`ghost-${index}`}
                className="ghost-bar"
                style={{ animationDelay: `${(-0.4 * index).toFixed(2)}s` }}
                x={x}
                y={baseline - 18 - index * 8}
                width={bw}
                height={18 + index * 8}
                rx="3"
                fill="var(--line)"
              />
            );
          })}
          <text x={width / 2} y="18" textAnchor="middle" className="svg-figure-label">
            NO PACKAGES SCANNED YET
          </text>
        </>
      )}
    </svg>
  );
}
