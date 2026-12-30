import { ArrowClockwiseIcon, ArrowDownIcon, DownloadSimpleIcon, SparkleIcon, XIcon } from "@phosphor-icons/react";
import type { useUpdater } from "../hooks/useUpdater";

type Updater = ReturnType<typeof useUpdater>;

export function UpdateModal({
  updater,
  currentVersion,
}: {
  updater: Updater;
  currentVersion: string;
}) {
  if (!updater.modalVisible || !updater.update) return null;

  const { status, update, percent, error } = updater;
  const busy = status === "downloading" || status === "installing";

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label={`DistroMigrator v${update.version} update available`}
      style={{
        position: "fixed",
        inset: 0,
        zIndex: 9998,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        padding: 20,
        background: "rgba(9, 13, 20, 0.72)",
        backdropFilter: "blur(8px)",
      }}
    >
      <div
        style={{
          width: "min(92vw, 500px)",
          padding: "24px 26px",
          borderRadius: 20,
          border: "1px solid var(--border-subtle, rgba(148,163,184,0.3))",
          background: "var(--surface-elevated, #151b26)",
          color: "var(--text-primary, inherit)",
          boxShadow: "0 28px 72px rgba(0, 0, 0, 0.5)",
          display: "grid",
          gap: 16,
        }}
      >
        <div style={{ display: "flex", alignItems: "flex-start", justifyContent: "space-between", gap: 12 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
            <span
              style={{
                width: 44,
                height: 44,
                borderRadius: 14,
                display: "inline-flex",
                alignItems: "center",
                justifyContent: "center",
                background: "rgba(56, 189, 248, 0.16)",
                color: "#38bdf8",
                flexShrink: 0,
              }}
            >
              <SparkleIcon size={22} weight="fill" />
            </span>
            <div>
              <span className="section-kicker" style={{ display: "block", marginBottom: 2 }}>
                New update available
              </span>
              <h2 style={{ margin: 0, fontSize: "1.25rem", lineHeight: 1.2 }}>
                DistroMigrator v{update.version}
              </h2>
              <p style={{ margin: "4px 0 0", fontSize: "0.82rem", opacity: 0.78 }}>
                v{currentVersion} → <strong>v{update.version}</strong> · Signed &amp; verified release
              </p>
            </div>
          </div>
          {!busy && (
            <button
              type="button"
              className="icon-button"
              aria-label="Close update modal"
              onClick={updater.dismissModal}
            >
              <XIcon size={16} weight="bold" />
            </button>
          )}
        </div>

        {update.notes && (
          <div
            style={{
              maxHeight: 160,
              overflowY: "auto",
              padding: "12px 14px",
              borderRadius: 12,
              border: "1px solid var(--border-subtle, rgba(148,163,184,0.22))",
              background: "var(--surface-base, rgba(0,0,0,0.16))",
              fontSize: "0.84rem",
              lineHeight: 1.5,
              whiteSpace: "pre-wrap",
            }}
          >
            {update.notes}
          </div>
        )}

        {status === "downloading" && (
          <div style={{ display: "grid", gap: 8 }}>
            <div style={{ display: "flex", justifyContent: "space-between", fontSize: "0.84rem" }}>
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <DownloadSimpleIcon size={15} weight="bold" /> Downloading signed update…
              </span>
              <strong>{percent === null ? "…" : `${percent}%`}</strong>
            </div>
            <div
              className="settings-update-progress"
              role="progressbar"
              aria-valuenow={percent ?? undefined}
              aria-valuemin={0}
              aria-valuemax={100}
            >
              <span
                style={{ width: `${percent ?? 35}%` }}
                className={percent === null ? "is-indeterminate" : ""}
              />
            </div>
          </div>
        )}

        {status === "installing" && (
          <p style={{ margin: 0, fontSize: "0.88rem", display: "flex", alignItems: "center", gap: 8 }}>
            <ArrowClockwiseIcon size={16} weight="bold" className="is-spinning" />
            Applying v{update.version} and restarting DistroMigrator automatically…
          </p>
        )}

        {error && (
          <p className="settings-update-error" role="alert" style={{ margin: 0 }}>
            {error}
          </p>
        )}

        <div style={{ display: "flex", justifyContent: "flex-end", gap: 10, flexWrap: "wrap" }}>
          {!busy && (
            <button type="button" className="button button-quiet" onClick={updater.dismissModal}>
              Later
            </button>
          )}
          {status === "ready" ? (
            <button type="button" className="button button-primary" onClick={() => void updater.restart()}>
              <ArrowClockwiseIcon size={15} weight="bold" /> Restart &amp; Apply Update
            </button>
          ) : (
            <button
              type="button"
              className="button button-primary"
              disabled={busy}
              onClick={() => void updater.downloadAndRestart()}
            >
              <ArrowDownIcon size={15} weight="bold" />{" "}
              {status === "downloading"
                ? `Downloading ${percent ?? ""}%`
                : status === "installing"
                  ? "Restarting…"
                  : "Update & Restart Now"}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
