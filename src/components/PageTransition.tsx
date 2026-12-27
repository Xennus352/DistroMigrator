/**
 * Decorative page-transition overlay: a thin SVG outline traces itself around
 * the content shell, a few secondary marks stagger in, then the sheet fades.
 * All motion lives in src/styles/transition.css (load that file after
 * App.css and motion.css). It is purely visual: pointer-events are disabled
 * at every moment, so it never blocks clicks or navigation.
 *
 * Total runtime is PAGE_TRANSITION_MS (640ms); the component keeps no state
 * and owns no timers, so it can be unmounted at any point.
 */
export const PAGE_TRANSITION_MS = 640;

export type PageTransitionProps = {
  /** Current view id. Remounts the overlay so the draw-in restarts on change. */
  viewKey: string;
  /** 1 for forward navigation, negative for backward. Mirrors the accents. */
  direction?: number;
  className?: string;
};

export function PageTransition({ viewKey, direction = 1, className = "" }: PageTransitionProps) {
  const dir = direction < 0 ? -1 : 1;

  return (
    <div
      key={viewKey}
      className={`page-transition ${className}`.trim()}
      data-dir={dir}
      aria-hidden="true"
    >
      <svg
        className="page-transition-svg"
        viewBox="0 0 1000 620"
        preserveAspectRatio="none"
        focusable="false"
      >
        {/* Outer frame: the main line that traces the content area. */}
        <rect
          className="page-transition-outline"
          x="1.2"
          y="1.2"
          width="997.6"
          height="617.6"
          rx="13"
          ry="13"
          pathLength={1}
          vectorEffect="non-scaling-stroke"
        />
        {/* Quiet inner echo frame, drawn a beat behind the main line. */}
        <rect
          className="page-transition-echo"
          x="7.5"
          y="7.5"
          width="985"
          height="605"
          rx="9"
          ry="9"
          pathLength={1}
          vectorEffect="non-scaling-stroke"
        />
        {/* Corner bracket, accent rule and dot at the top-left. */}
        <path
          className="page-transition-tick page-transition-tick--lead"
          d="M22 54V22H54"
          pathLength={1}
          vectorEffect="non-scaling-stroke"
        />
        <circle className="page-transition-dot" cx="64" cy="22" r="3.2" />
        <path
          className="page-transition-rule"
          d="M74 22H156"
          pathLength={1}
          vectorEffect="non-scaling-stroke"
        />
        {/* Mirrored corner bracket at the bottom-right. */}
        <path
          className="page-transition-tick page-transition-tick--tail"
          d="M978 566V598H946"
          pathLength={1}
          vectorEffect="non-scaling-stroke"
        />
        {/* Short diagonal slash near the opposite corner. */}
        <path
          className="page-transition-slash"
          d="M912 92L968 36"
          pathLength={1}
          vectorEffect="non-scaling-stroke"
        />
      </svg>
    </div>
  );
}
