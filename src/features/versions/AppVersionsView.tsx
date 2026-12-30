import { useEffect, useState, type FormEvent } from "react";
import {
  ArrowClockwiseIcon,
  ArrowDownIcon,
  DownloadSimpleIcon,
  PackageIcon,
  PaperPlaneRightIcon,
  TrashIcon,
} from "@phosphor-icons/react";
import type { AppBuildInfo, SystemInfo } from "../../types";
import type { useUpdater } from "../../hooks/useUpdater";
import type { RequirementsState } from "../../hooks/useRequirements";
import type { PanelRealtimeState } from "../../hooks/usePanelRealtime";
import { LiquidPanel } from "../liquid-edges/LiquidPanel";
import { getAppBuildInfo, isNative, uninstallApplication } from "../../lib/tauri";
import { Doodle, Person } from "../../figures/Figure";
import { CompleteCheck, useKeyedOneShot } from "../../motion/useCompletion";
import { openPanelPage, submitDesktopPost } from "../../lib/panel";
import { useI18n } from "../../i18n/I18nContext";

type Updater = ReturnType<typeof useUpdater>;

export function AppVersionsView({
  system,
  updater,
  requirements,
  panel,
}: {
  system: SystemInfo | null;
  updater: Updater;
  requirements: RequirementsState;
  panel: PanelRealtimeState;
}) {
  const { t } = useI18n();
  const [buildInfo, setBuildInfo] = useState<AppBuildInfo | null>(null);
  const [uninstalling, setUninstalling] = useState(false);
  const [uninstallError, setUninstallError] = useState<string | null>(null);
  const [pageError, setPageError] = useState<string | null>(null);
  const [feedbackOpen, setFeedbackOpen] = useState(false);
  const [feedbackTitle, setFeedbackTitle] = useState("");
  const [feedbackBody, setFeedbackBody] = useState("");
  const [feedbackAuthor, setFeedbackAuthor] = useState("");
  const [feedbackBusy, setFeedbackBusy] = useState(false);
  const [feedbackNotice, setFeedbackNotice] = useState<string | null>(null);

  useEffect(() => {
    void getAppBuildInfo().then(setBuildInfo).catch(() => {});
  }, []);

  const panelInfo = panel.info;
  const panelError = pageError ?? panel.error;

  const openPage = (page: "releases" | "guides" | "community") => {
    setPageError(null);
    void openPanelPage(page).catch(() => setPageError("Could not open the dashboard in your browser."));
  };

  const handleFeedbackSubmit = async (event: FormEvent) => {
    event.preventDefault();
    if (feedbackBusy) return;
    setFeedbackBusy(true);
    setFeedbackNotice(null);
    setPageError(null);
    try {
      const osTag = system?.distro?.name ?? system?.os ?? "Desktop";
      await submitDesktopPost({
        title: feedbackTitle,
        body: `${feedbackBody}\n\n— Sent from DistroMigrator v${displayVersion} (${osTag})`,
        author: feedbackAuthor,
        category: system?.os === "Windows" ? "windows" : "linux",
      });
      setFeedbackTitle("");
      setFeedbackBody("");
      setFeedbackNotice("Sent live to DistroMigrator Panel & Community!");
      setFeedbackOpen(false);
    } catch (cause) {
      setPageError(cause instanceof Error ? cause.message : "Could not send feedback.");
    } finally {
      setFeedbackBusy(false);
    }
  };

  const windowsApp = isNative && (system?.os === "Windows" || /Win/i.test(navigator.platform));
  const canLaunchUninstaller = Boolean(buildInfo?.uninstallSupported || windowsApp);
  const uninstallBusy =
    uninstalling ||
    requirements.installing !== null ||
    requirements.installingAll ||
    updater.status === "downloading";

  const handleUninstall = async () => {
    if (uninstallBusy) return;
    setUninstalling(true);
    setUninstallError(null);
    try {
      await uninstallApplication();
    } catch (cause) {
      setUninstallError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setUninstalling(false);
    }
  };

  const { status, update, version, percent, error } = updater;
  const displayVersion = version !== "Preview" ? version : buildInfo?.version ?? "0.3.0";
  const updateReady = useKeyedOneShot(status === "available" ? update?.version ?? "available" : null);
  const updateDownloaded = useKeyedOneShot(status === "ready" ? "ready" : null);
  const updatePhase =
    status === "error"
      ? "error"
      : status === "checking" || status === "downloading"
        ? "busy"
        : status === "ready" || status === "current"
          ? "done"
          : "idle";

  return (
    <div className="view-stack settings-view settings-redesign app-versions-view">
      <header className="settings-heading">
        <div>
          <span className="section-kicker">{t("Version and packaging")}</span>
          <h2>{t("App versions")}</h2>
          <p>{t("Manage DistroMigrator version, updates, packaging, and removal.")}</p>
        </div>
        <div className="heading-doodles" aria-hidden="true" data-amb="group">
          <Person hat="bow" pose="wave" size={44} />
          <Doodle kind="check" size={30} />
          <span className={`settings-version-pill${updateReady ? " is-badge-pop" : ""}`}>v{displayVersion}</span>
        </div>
      </header>

      <LiquidPanel className="settings-info-panel app-build-panel" accent="violet">
        <div className="settings-section-top">
          <div>
            <span className="section-kicker">{t("Current installation")}</span>
            <h3>DistroMigrator v{displayVersion}</h3>
          </div>
          <span className="settings-info-icon"><PackageIcon size={18} weight="bold" /></span>
        </div>
        <div className="app-build-grid">
          <div>
            <span>{t("Installed version")}</span>
            <strong>v{displayVersion}</strong>
          </div>
          <div>
            <span>{t("Package format")}</span>
            <strong>{buildInfo?.packageFormat ?? (isNative ? "Desktop bundle" : "Web Preview")}</strong>
          </div>
          <div>
            <span>{t("Platform")}</span>
            <strong>
              {system?.distro?.name ?? system?.os ?? buildInfo?.targetOs ?? "—"} ·{" "}
              {system?.architecture ?? buildInfo?.targetArch ?? "—"}
            </strong>
          </div>
          <div>
            <span>{t("Build profile")}</span>
            <strong>{buildInfo?.buildProfile ?? "production"}</strong>
          </div>
        </div>
      </LiquidPanel>

      <LiquidPanel className="settings-update-panel" accent="cyan">
        <div className="settings-update-content" data-phase={updatePhase}>
          <div className="settings-update-mark" data-amb="sway">
            <DownloadSimpleIcon size={21} weight="bold" />
          </div>
          <div className="settings-update-copy">
            <span className="section-kicker">{t("Application updates")}</span>
            <h3>
              {status === "available" || status === "downloading" || status === "ready"
                ? `Version ${update?.version} is available`
                : status === "current"
                  ? t("You're up to date")
                  : status === "unavailable"
                    ? t("Update feed unavailable")
                    : t("Keep DistroMigrator current")}
              {(status === "current" || status === "ready") && (
                <CompleteCheck on={status === "ready" ? updateDownloaded : updateReady} size={16} />
              )}
            </h3>
            <p>
              {status === "downloading"
                ? "Downloading and verifying the signed update…"
                : status === "ready"
                  ? "The update is verified and ready to install."
                  : status === "available"
                    ? "A signed update is ready from GitHub Releases."
                    : status === "checking"
                      ? "Checking GitHub Releases…"
                      : status === "unavailable"
                        ? "Check that a published GitHub release includes a valid latest.json file, then try again."
                        : "Get the latest improvements and fixes from GitHub Releases."}
            </p>
            {update?.notes && (status === "available" || status === "ready") && (
              <p className="settings-release-notes">{update.notes}</p>
            )}
          </div>
          <div className="settings-update-action">
            {status === "available" && (
              <button className="button button-primary" onClick={() => void updater.downloadAndRestart()}>
                <ArrowDownIcon size={15} weight="bold" /> {t("Update & Restart")}
              </button>
            )}
            {status === "installing" && (
              <span className="update-checking">
                <span /> Restarting…
              </span>
            )}
            {status === "downloading" && (
              <strong className="update-percent">
                {percent === null ? "Downloading…" : `${percent}%`}
              </strong>
            )}
            {status === "ready" && (
              <button className="button button-primary" onClick={() => void updater.restart()}>
                <ArrowClockwiseIcon size={15} weight="bold" /> {t("Restart now")}
              </button>
            )}
            {(status === "idle" || status === "current" || status === "unavailable" || status === "error") && (
              <button
                className={`button button-quiet${status === "error" ? " is-retry-pulse" : ""}`}
                onClick={() => void updater.check()}
              >
                <ArrowClockwiseIcon size={15} weight="bold" /> {t("Check for updates")}
              </button>
            )}
            {status === "checking" && (
              <span className="update-checking">
                <span /> {t("Checking")}
              </span>
            )}
          </div>
        </div>
        {status === "downloading" && (
          <div
            className="settings-update-progress"
            role="progressbar"
            aria-valuenow={percent ?? undefined}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-label="Update download progress"
            data-phase={updatePhase}
          >
            <span
              style={{ width: `${percent ?? 30}%` }}
              className={`${percent === null ? "is-indeterminate" : ""}${percent === 100 ? " is-finished" : ""}`}
            />
          </div>
        )}
        {error && (
          <p className="settings-update-error" data-phase={updatePhase} role="alert">
            {error}
          </p>
        )}
      </LiquidPanel>

      <LiquidPanel className="settings-info-panel settings-panel-links" accent="mint">
        <div className="settings-section-top">
          <div>
            <span className="section-kicker">
              {t("DistroMigrator dashboard")} · {panel.connected ? "Live connected" : "Reconnecting…"}
            </span>
            <h3>{panelInfo?.message?.title || t("Releases and support")}</h3>
            <p>
              {panelInfo?.message?.intro ||
                "Find release downloads, migration guides, and community support on the dashboard."}
            </p>
            {panelInfo?.release && (
              <p className="settings-release-notes">
                Latest published release: v{panelInfo.release.version} · {panelInfo.release.channel}
                {panelInfo.release.publishedAt ? ` · ${panelInfo.release.publishedAt}` : ""}
                {panelInfo.release.platforms?.length ? ` · ${panelInfo.release.platforms.join(", ")}` : ""}. Use the
                signed updater above to install updates.
              </p>
            )}
            {panelInfo && panelInfo.managedDownloadCount > 0 && (
              <p className="settings-release-notes">
                {panelInfo.managedDownloadCount} dashboard download
                {panelInfo.managedDownloadCount === 1 ? "" : "s"} available.
              </p>
            )}
            {panelInfo && !panelInfo.contentAvailable && (
              <p className="settings-release-notes">Dashboard news is temporarily unavailable.</p>
            )}
            {feedbackNotice && (
              <p className="settings-release-notes" role="status">
                {feedbackNotice}
              </p>
            )}
            {panelError && (
              <p className="settings-update-error" role="status">
                {panelError}
              </p>
            )}
          </div>
          <div className="settings-panel-actions">
            <button className="button button-quiet" onClick={() => void panel.refresh()}>
              <ArrowClockwiseIcon size={14} weight="bold" /> Sync
            </button>
            <button className="button button-quiet" onClick={() => openPage("releases")}>
              {t("Releases ↗")}
            </button>
            <button className="button button-quiet" onClick={() => openPage("guides")}>
              {t("Guides ↗")}
            </button>
            <button className="button button-quiet" onClick={() => openPage("community")}>
              {t("Community ↗")}
            </button>
            {panelInfo?.appControl?.reportsEnabled !== false && (
              <button className="button button-primary" onClick={() => setFeedbackOpen((v) => !v)}>
                <PaperPlaneRightIcon size={14} weight="bold" /> {feedbackOpen ? "Close" : "Send to Panel"}
              </button>
            )}
          </div>
        </div>
        {feedbackOpen && (
          <form onSubmit={(e) => void handleFeedbackSubmit(e)} style={{ marginTop: 16, display: "grid", gap: 10 }}>
            <input
              type="text"
              placeholder="Your name (optional)"
              maxLength={60}
              value={feedbackAuthor}
              onChange={(e) => setFeedbackAuthor(e.target.value)}
              style={{ padding: "10px 12px", borderRadius: 10, border: "1px solid var(--border-subtle)", background: "var(--surface-base)", color: "inherit" }}
            />
            <input
              type="text"
              required
              minLength={4}
              maxLength={120}
              placeholder="Title (e.g. Feedback, question, or bug report)"
              value={feedbackTitle}
              onChange={(e) => setFeedbackTitle(e.target.value)}
              style={{ padding: "10px 12px", borderRadius: 10, border: "1px solid var(--border-subtle)", background: "var(--surface-base)", color: "inherit" }}
            />
            <textarea
              required
              minLength={10}
              maxLength={2500}
              rows={3}
              placeholder="Describe your experience or issue — it will appear in DistroMigrator Panel in real time."
              value={feedbackBody}
              onChange={(e) => setFeedbackBody(e.target.value)}
              style={{ padding: "10px 12px", borderRadius: 10, border: "1px solid var(--border-subtle)", background: "var(--surface-base)", color: "inherit" }}
            />
            <div>
              <button type="submit" className="button button-primary" disabled={feedbackBusy}>
                <PaperPlaneRightIcon size={14} weight="bold" /> {feedbackBusy ? "Sending…" : "Send live to Panel"}
              </button>
            </div>
          </form>
        )}
      </LiquidPanel>

      <LiquidPanel className="settings-uninstall-panel" accent="cyan">
        <div className="settings-section-top">
          <div>
            <span className="section-kicker">{t("Remove application")}</span>
            <h3>{t("Uninstall DistroMigrator")}</h3>
            <p>
              {canLaunchUninstaller
                ? t("Close this app and open the Windows uninstaller. Your exported backups and migrated applications stay on your computer.")
                : buildInfo?.uninstallHint ??
                  "Remove DistroMigrator using your operating system's package manager. Your exported backups stay untouched."}
            </p>
          </div>
          {canLaunchUninstaller && (
            <button
              className="button button-quiet settings-uninstall-button"
              onClick={() => void handleUninstall()}
              disabled={uninstallBusy}
            >
              <TrashIcon size={15} weight="bold" />{" "}
              {uninstalling ? t("Opening uninstaller…") : t("Uninstall DistroMigrator")}
            </button>
          )}
        </div>
        {uninstallError && (
          <p className="settings-uninstall-error" role="alert">
            {uninstallError}
          </p>
        )}
      </LiquidPanel>
    </div>
  );
}
