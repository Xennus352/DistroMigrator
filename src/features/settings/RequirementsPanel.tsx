import { useRef } from "react";
import {
  ArrowClockwiseIcon,
  CheckCircleIcon,
  DownloadSimpleIcon,
  WarningCircleIcon,
} from "@phosphor-icons/react";
import type { RequirementsState } from "../../hooks/useRequirements";
import { LiquidPanel } from "../liquid-edges/LiquidPanel";
import { useStaggerIn } from "../motion/useStaggerIn";

export function RequirementsPanel({ requirements }: { requirements: RequirementsState }) {
  const {
    requirements: items,
    loading,
    installing,
    installingAll,
    error,
    lastResult,
    autoInstall,
    setAutoInstall,
    refresh,
    installOne,
    installAll,
  } = requirements;

  const ready = items.filter((item) => item.installed).length;
  const missing = items.filter((item) => !item.installed && item.installable);
  const busy = installing !== null || installingAll;
  const listRef = useRef<HTMLDivElement>(null);
  useStaggerIn(listRef, "[data-list-item]", {
    deps: [items.length],
    y: 8,
    scale: 1,
    duration: 0.45,
    stagger: 0.05,
  });

  return (
    <LiquidPanel className="settings-requirements-panel" accent="cyan">
      <div className="settings-section-top" data-enter>
        <div>
          <span className="section-kicker">Setup</span>
          <h3>
            Requirements <span>{items.length ? `${ready} of ${items.length} ready` : "checking"}</span>
          </h3>
        </div>
        <div className="settings-requirement-actions">
          {missing.length > 0 && (
            <button className="button button-primary" onClick={() => void installAll()} disabled={busy}>
              <DownloadSimpleIcon size={16} />
              {installingAll ? "Installing…" : `Install ${missing.length} missing`}
            </button>
          )}
          <button className="button button-quiet" onClick={() => void refresh()} disabled={loading || busy}>
            <ArrowClockwiseIcon size={16} className={loading ? "is-spinning" : ""} />
            Rescan
          </button>
        </div>
      </div>

      <p className="settings-requirements-intro" data-enter>
        DistroMigrator uses these runtimes and package managers to scan and install packages. Setup only
        installs missing tools; it never removes existing applications or overwrites your configuration files.
      </p>

      <div
        className="settings-requirement-list"
        data-enter
        ref={listRef}
        data-phase={busy ? "busy" : lastResult?.success ? "done" : lastResult || error ? "error" : "idle"}
        data-complete={lastResult?.success ? "true" : undefined}
      >
        {items.map((item) => (
          <div className={`settings-requirement-row ${item.installed ? "is-ready" : ""}`} key={item.id} data-list-item>
            <span className="settings-requirement-status">
              {item.installed ? (
                <CheckCircleIcon size={18} weight="fill" />
              ) : (
                <WarningCircleIcon size={18} weight="regular" />
              )}
            </span>
            <div className="settings-requirement-copy">
              <strong>
                {item.name}
                {item.required && <em>Required</em>}
              </strong>
              <small>
                {item.installed ? item.version || "Installed and ready" : item.detail}
                {!item.installed && item.installHint ? ` ${item.installHint}` : ""}
              </small>
            </div>
            {!item.installed && item.installable ? (
              <button
                className="button button-quiet"
                onClick={() => void installOne(item.id)}
                disabled={busy}
                title={item.installHint}
              >
                {installing === item.id ? "Installing…" : "Install"}
              </button>
            ) : (
              <span className="settings-requirement-state">
                {item.installed ? "Ready" : item.installable ? "Optional" : "Manual"}
              </span>
            )}
          </div>
        ))}
        {!items.length && (
          loading ? (
            <div className="requirements-skeleton" aria-hidden="true">
              {[0, 1, 2].map((i) => (
                <div className="requirements-skeleton-row" key={i}>
                  <span className="requirements-skeleton-dot" />
                  <span className="requirements-skeleton-line" />
                </div>
              ))}
            </div>
          ) : (
            <p className="settings-no-managers">
              Requirements are checked inside the desktop app.
            </p>
          )
        )}
      </div>

      <label className="settings-requirement-toggle" data-enter>
        <input
          type="checkbox"
          checked={autoInstall}
          onChange={(event) => setAutoInstall(event.target.checked)}
        />
        <span>
          Install safe user-level requirements automatically on launch (WinGet and Scoop). Administrator-level
          tools such as Chocolatey, Flatpak, and Snap always ask first.
        </span>
      </label>

      {lastResult && (
        <p
          className={`settings-requirement-result ${lastResult.success ? "is-success" : "is-error"}`}
          role="status"
        >
          {lastResult.message}
        </p>
      )}
      {error && (
        <p className="settings-requirement-result is-error" role="alert">
          {error}
        </p>
      )}
    </LiquidPanel>
  );
}
