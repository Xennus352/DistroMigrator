import { useRef, useState } from "react";
import {
  ArrowClockwiseIcon,
  CheckCircleIcon,
  DownloadSimpleIcon,
  ShieldCheckIcon,
  WarningCircleIcon,
} from "@phosphor-icons/react";
import type { RequirementsState } from "../../hooks/useRequirements";
import type { RequirementInfo } from "../../types";
import { LiquidPanel } from "../liquid-edges/LiquidPanel";
import { useStaggerIn } from "../motion/useStaggerIn";
import { useI18n } from "../../i18n/I18nContext";

export function RequirementsPanel({ requirements }: { requirements: RequirementsState }) {
  const { t } = useI18n();
  const [pendingApproval, setPendingApproval] = useState<RequirementInfo | null>(null);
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
                onClick={() => setPendingApproval(item)}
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

      {pendingApproval && (
        <div
          role="dialog"
          aria-modal="true"
          aria-label={`Confirm ${pendingApproval.name} installation`}
          style={{
            position: "fixed",
            inset: 0,
            zIndex: 9999,
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            padding: 20,
            background: "rgba(9, 13, 20, 0.68)",
            backdropFilter: "blur(6px)",
          }}
          onClick={() => setPendingApproval(null)}
        >
          <div
            onClick={(e) => e.stopPropagation()}
            style={{
              width: "min(92vw, 480px)",
              padding: "22px 24px",
              borderRadius: 18,
              border: "1px solid var(--border-subtle, rgba(148,163,184,0.3))",
              background: "var(--surface-elevated, #151b26)",
              color: "var(--text-primary, inherit)",
              boxShadow: "0 24px 64px rgba(0,0,0,0.45)",
              display: "grid",
              gap: 14,
            }}
          >
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <ShieldCheckIcon size={22} weight="bold" />
              <strong style={{ fontSize: "1.05rem" }}>
                Permission required to install {pendingApproval.name}
              </strong>
            </div>
            <p style={{ margin: 0, fontSize: "0.9rem", lineHeight: 1.5, opacity: 0.88 }}>
              {pendingApproval.installHint || pendingApproval.detail}
            </p>
            <div style={{ display: "flex", gap: 10, justifyContent: "flex-end", flexWrap: "wrap", marginTop: 4 }}>
              <button
                className="button button-quiet"
                onClick={() => setPendingApproval(null)}
              >
                Cancel
              </button>
              <button
                className="button button-primary"
                disabled={busy}
                onClick={() => {
                  const target = pendingApproval;
                  setPendingApproval(null);
                  void installOne(target.id);
                }}
              >
                Allow &amp; Install {pendingApproval.name}
              </button>
            </div>
          </div>
        </div>
      )}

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
