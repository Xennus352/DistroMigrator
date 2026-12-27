import { useEffect } from "react";
import { XIcon, CheckCircleIcon, WarningCircleIcon, InfoIcon, SpinnerIcon, SparkleIcon } from "@phosphor-icons/react";
import { useDynamicIsland, type IslandKind } from "../features/dynamic-island/DynamicIslandContext";
import { useSound } from "../hooks/useSound";
import { Person } from "../figures/Figure";

const KIND_ICONS: Record<IslandKind, typeof InfoIcon> = {
  info: InfoIcon,
  progress: SpinnerIcon,
  success: CheckCircleIcon,
  error: WarningCircleIcon,
  recommendation: SparkleIcon,
};

const AUTO_CLOSE_MS = 4200;

export function DynamicIsland() {
  const { notice, dismiss } = useDynamicIsland();
  const { play } = useSound();

  useEffect(() => {
    if (!notice || notice.kind === "progress") return;
    if (!notice.silent) play();
  }, [notice?.id, notice?.kind, notice?.silent, play]);

  useEffect(() => {
    if (!notice || notice.kind === "progress" || notice.dismissible === false) return;
    const timer = window.setTimeout(() => dismiss(notice.id), AUTO_CLOSE_MS);
    return () => window.clearTimeout(timer);
  }, [notice?.id, notice?.kind, notice?.dismissible, dismiss]);

  if (!notice) return null;
  const Icon = KIND_ICONS[notice.kind];
  const figure = notice.kind === "success" ? "cheer" : notice.kind === "error" ? "lean" : null;

  return (
    <div className="dynamic-island-layer" role="status" aria-live="polite" aria-atomic="true">
      <div className="dynamic-island" data-kind={notice.kind} data-phase={notice.kind} data-amb="section">
        {notice.kind === "success" && <span className="island-ring" aria-hidden="true" />}
        <div className="dynamic-island-content">
          {figure ? (
            <span className="dynamic-island-figure">
              <Person hat={notice.kind === "success" ? "cap" : "beanie"} pose={figure} size={26} />
            </span>
          ) : (
            <span className={`dynamic-island-icon ${notice.kind === "progress" ? "is-spinning" : ""}`}>
              <Icon size={17} weight="bold" />
            </span>
          )}
          <div className="dynamic-island-copy">
            <strong className="dynamic-island-title">{notice.title}</strong>
            <span className="dynamic-island-message">{notice.message}</span>
          </div>
          {notice.dismissible !== false && (
            <button className="island-dismiss" onClick={() => dismiss(notice.id)} aria-label="Dismiss notification">
              <XIcon size={13} weight="bold" />
            </button>
          )}
        </div>
        {typeof notice.progress === "number" && notice.kind === "progress" && (
          <div className="island-progress-track island-inline-progress">
            <span className={`island-progress-fill${notice.progress >= 1 ? " is-finished" : ""}`} style={{ transform: `scaleX(${notice.progress})` }} />
          </div>
        )}
      </div>
    </div>
  );
}
