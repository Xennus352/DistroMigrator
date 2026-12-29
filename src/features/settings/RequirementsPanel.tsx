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
import { useI18n } from "../../i18n/I18nContext";

export function RequirementsPanel({ requirements }: { requirements: RequirementsState }) {
  const { t } = useI18n();
  const {
    requirements: items,
    loading,
    installing,
    installingAll,
    error,
    lastResult,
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
          <span className="section-kicker">{t("Setup")}</span>
          <h3>
            {t("Requirements")} <span>{items.length ? `${ready} of ${items.length} ready` : "checking"}</span>
          </h3>
        </div>
        <div className="settings-requirement-actions">
          {missing.length > 0 && (
            <button className="button button-primary" onClick={() => void installAll()} disabled={busy}>
              <DownloadSimpleIcon size={16} />
              {installingAll ? t("Installing…") : `Install ${missing.length} missing`}
            </button>
          )}
          <button className="button button-quiet" onClick={() => void refresh()} disabled={loading || busy}>
            <ArrowClockwiseIcon size={16} className={loading ? "is-spinning" : ""} />
            {t("Rescan")}
          </button>
        </div>
      </div>

      <p className="settings-requirements-intro" data-enter>
        DistroMigrator uses these runtimes and package managers to scan, map cross-OS packages, and
        install packages. Setup only installs missing tools; it never removes existing applications or
        overwrites your configuration files.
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
                {item.required && <em>{t("Required")}</em>}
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
                {installing === item.id ? t("Installing…") : t("Install")}
              </button>
            ) : (
              <span className="settings-requirement-state">
                {item.installed ? t("Ready") : item.installable ? t("Optional") : t("Manual")}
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
