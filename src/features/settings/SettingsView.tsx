import { useEffect, useRef, useState } from "react";
import { ArrowClockwiseIcon, ArrowDownIcon, CheckCircleIcon, DownloadSimpleIcon, FileMdIcon, ShieldCheckIcon, TrashIcon } from "@phosphor-icons/react";
import type { SystemInfo } from "../../types";
import type { useUpdater } from "../../hooks/useUpdater";
import type { RequirementsState } from "../../hooks/useRequirements";
import { LiquidPanel } from "../liquid-edges/LiquidPanel";
import { exportActivityLog, isNative, uninstallApplication } from "../../lib/tauri";
import type { ActivityRecord } from "../dynamic-island/DynamicIslandContext";
import { RequirementsPanel } from "./RequirementsPanel";
import { useStaggerIn } from "../motion/useStaggerIn";
import { Doodle, Person } from "../../figures/Figure";
import { useMotion, type MotionLevel } from "../../motion/MotionProvider";
import { CompleteCheck, useKeyedOneShot } from "../../motion/useCompletion";
import { fetchPanelInfo, openPanelPage, type PanelInfo } from "../../lib/panel";

type Updater = ReturnType<typeof useUpdater>;

export function SettingsView({ system, onRescan, updater, requirements, activities }: { system: SystemInfo | null; onRescan: () => void; updater: Updater; requirements: RequirementsState; activities: ActivityRecord[] }) {
  const motion = useMotion();
  const motionLevels: { id: MotionLevel; label: string }[] = [
    { id: "full", label: "Full" },
    { id: "calm", label: "Calm" },
    { id: "off", label: "Off" },
  ];
  const [uninstalling, setUninstalling] = useState(false);
  const [uninstallError, setUninstallError] = useState<string | null>(null);
  const [exportingLog, setExportingLog] = useState(false);
  const [logMessage, setLogMessage] = useState<string | null>(null);
  const [panelInfo, setPanelInfo] = useState<PanelInfo | null>(null);
  const [panelError, setPanelError] = useState<string | null>(null);
  useEffect(() => {
    const controller = new AbortController();
    const timeout = window.setTimeout(() => {
      setPanelError("Dashboard news is temporarily unavailable.");
      controller.abort();
    }, 8000);
    void fetchPanelInfo(controller.signal)
      .then(setPanelInfo)
      .catch(() => { if (!controller.signal.aborted) setPanelError("Dashboard news is temporarily unavailable."); })
      .finally(() => window.clearTimeout(timeout));
    return () => { controller.abort(); window.clearTimeout(timeout); };
  }, []);
  const openPage = (page: "releases" | "guides" | "community") => {
    void openPanelPage(page).catch(() => setPanelError("Could not open the dashboard in your browser."));
  };
  const windowsApp = isNative && (system?.os === "Windows" || /Win/i.test(navigator.platform));
  const uninstallBusy = uninstalling || requirements.installing !== null || requirements.installingAll || updater.status === "downloading";
  const handleUninstall = async () => {
    if (uninstallBusy) return;
    setUninstalling(true);
    setUninstallError(null);
    try { await uninstallApplication(); }
    catch (cause) { setUninstallError(cause instanceof Error ? cause.message : String(cause)); }
    finally { setUninstalling(false); }
  };
  const handleExportLog = async () => {
    setExportingLog(true);
    setLogMessage(null);
    try {
      const path = await exportActivityLog(activities, system, updater.version);
      setLogMessage(path ? `Saved activity log to ${path}` : "Log export cancelled.");
    } catch (cause) {
      setLogMessage(`Could not export log: ${cause instanceof Error ? cause.message : String(cause)}`);
    } finally { setExportingLog(false); }
  };
  const [showAll, setShowAll] = useState(false);
  const managers = system?.packageManagers ?? [];
  const visible = showAll ? managers : managers.filter((manager) => manager.available);
  const available = managers.filter((manager) => manager.available).length;
  const managerGridRef = useRef<HTMLDivElement>(null);
  useStaggerIn(managerGridRef, "[data-list-item]", {
    deps: [managers.length, showAll],
    y: 6,
    scale: 1,
    duration: 0.35,
    stagger: 0.03,
  });
  const { status, update, version, percent, error } = updater;
  const updateReady = useKeyedOneShot(status === "available" ? update?.version ?? "available" : null);
  const updateDownloaded = useKeyedOneShot(status === "ready" ? "ready" : null);
  const updatePhase =
    status === "error" ? "error" : status === "checking" || status === "downloading" ? "busy" : status === "ready" || status === "current" ? "done" : "idle";

  return (
    <div className="view-stack settings-view settings-redesign">
      <header className="settings-heading">
        <div>
          <span className="section-kicker">Preferences and diagnostics</span>
          <h2>Settings</h2>
          <p>Keep your workspace current and see what this machine supports.</p>
        </div>
        <div className="heading-doodles" aria-hidden="true" data-amb="group">
          <Person hat="bow" pose="wave" size={44} />
          <Doodle kind="check" size={30} />
          <span className={`settings-version-pill${updateReady ? " is-badge-pop" : ""}`}>v{version}</span>
        </div>
      </header>

      <LiquidPanel className="settings-update-panel" accent="cyan">
        <div className="settings-update-content" data-phase={updatePhase}>
          <div className="settings-update-mark" data-amb="sway"><DownloadSimpleIcon size={21} weight="bold" /></div>
          <div className="settings-update-copy">
            <span className="section-kicker">Application updates</span>
            <h3>
              {status === "available" || status === "downloading" || status === "ready" ? `Version ${update?.version} is available` : status === "current" ? "You're up to date" : status === "unavailable" ? "Update feed unavailable" : "Keep DistroMigrator current"}
              {(status === "current" || status === "ready") && <CompleteCheck on={status === "ready" ? updateDownloaded : updateReady} size={16} />}
            </h3>
            <p>{status === "downloading" ? "Downloading and verifying the signed update…" : status === "ready" ? "The update is verified and ready to install." : status === "available" ? "A signed update is ready from GitHub Releases." : status === "checking" ? "Checking GitHub Releases…" : status === "unavailable" ? "Check that a published GitHub release includes a valid latest.json file, then try again." : "Get the latest improvements and fixes from GitHub Releases."}</p>
            {update?.notes && (status === "available" || status === "ready") && <p className="settings-release-notes">{update.notes}</p>}
          </div>
          <div className="settings-update-action">
            {status === "available" && <button className="button button-primary" onClick={() => void updater.download()}><ArrowDownIcon size={15} weight="bold" /> Download update</button>}
            {status === "downloading" && <strong className="update-percent">{percent === null ? "Downloading…" : `${percent}%`}</strong>}
            {status === "ready" && <button className="button button-primary" onClick={() => void updater.restart()}><ArrowClockwiseIcon size={15} weight="bold" /> Restart now</button>}
            {(status === "idle" || status === "current" || status === "unavailable" || status === "error") && <button className={`button button-quiet${status === "error" ? " is-retry-pulse" : ""}`} onClick={() => void updater.check()}><ArrowClockwiseIcon size={15} weight="bold" /> Check for updates</button>}
            {status === "checking" && <span className="update-checking"><span /> Checking</span>}
          </div>
        </div>
        {status === "downloading" && <div className="settings-update-progress" role="progressbar" aria-valuenow={percent ?? undefined} aria-valuemin={0} aria-valuemax={100} aria-label="Update download progress" data-phase={updatePhase}><span style={{ width: `${percent ?? 30}%` }} className={`${percent === null ? "is-indeterminate" : ""}${percent === 100 ? " is-finished" : ""}`} /></div>}
        {error && <p className="settings-update-error" data-phase={updatePhase} role="alert">{error}</p>}
      </LiquidPanel>

      <LiquidPanel className="settings-info-panel settings-panel-links" accent="mint">
        <div className="settings-section-top">
          <div>
            <span className="section-kicker">DistroMigrator dashboard</span>
            <h3>{panelInfo?.message?.title || "Releases and support"}</h3>
            <p>{panelInfo?.message?.intro || "Find release downloads, migration guides, and community support on the dashboard."}</p>
            {panelInfo?.release && <p className="settings-release-notes">Latest published release: v{panelInfo.release.version} · {panelInfo.release.channel}{panelInfo.release.publishedAt ? ` · ${panelInfo.release.publishedAt}` : ""}. Use the signed updater above to install updates.</p>}
            {panelInfo && panelInfo.managedDownloadCount > 0 && <p className="settings-release-notes">{panelInfo.managedDownloadCount} dashboard download{panelInfo.managedDownloadCount === 1 ? "" : "s"} available.</p>}
            {panelInfo && !panelInfo.contentAvailable && <p className="settings-release-notes">Dashboard news is temporarily unavailable.</p>}
            {panelError && <p className="settings-update-error" role="status">{panelError}</p>}
          </div>
          <div className="settings-panel-actions">
            <button className="button button-quiet" onClick={() => openPage("releases")}>Releases ↗</button>
            <button className="button button-quiet" onClick={() => openPage("guides")}>Guides ↗</button>
            <button className="button button-quiet" onClick={() => openPage("community")}>Community ↗</button>
          </div>
        </div>
      </LiquidPanel>

      <LiquidPanel className="settings-motion-panel" accent="violet">
        <div className="settings-section-top">
          <div>
            <span className="section-kicker">Motion</span>
            <h3>Animation level <span>{motion.level}</span></h3>
            <p>Full adds large idle loops and hover moves. Calm slows them down. Off stops all motion.</p>
            {motion.systemReduced && <p className="motion-level-note">Your system asks for reduced motion, so animations stay off.</p>}
          </div>
          <div className="settings-motion-switch" role="group" aria-label="Animation level">
            {motionLevels.map((item) => (
              <button
                key={item.id}
                className={motion.level === item.id ? "is-active" : ""}
                onClick={() => motion.setLevel(item.id)}
                aria-pressed={motion.level === item.id}
              >
                {item.label}
              </button>
            ))}
          </div>
        </div>
      </LiquidPanel>

      <RequirementsPanel requirements={requirements} />

      <LiquidPanel className="settings-info-panel settings-log-panel" accent="violet">
        <div className="settings-log-content">
          <span className="settings-info-icon"><FileMdIcon size={17} /></span>
          <div><span className="section-kicker">Diagnostics</span><h3>Export activity log</h3><p>Save the last {activities.length} operation messages from this app profile. The file may include package names or local paths; review it before sharing.</p>{logMessage && <p className="settings-log-result" role="status">{logMessage}</p>}</div>
          <button className="button button-quiet" onClick={() => void handleExportLog()} disabled={exportingLog}>{exportingLog ? "Preparing…" : "Export Markdown"}</button>
        </div>
      </LiquidPanel>

      <LiquidPanel className="settings-manager-panel" accent="mint">
        <div className="settings-section-top">
          <div><span className="section-kicker">This machine</span><h3>Package managers <span>{available} available</span></h3></div>
          <button className="button button-quiet" onClick={onRescan}><ArrowClockwiseIcon size={14} weight="bold" className={!managers.length ? "is-spinning" : ""} /> Rescan</button>
        </div>
        <div className="settings-manager-grid" ref={managerGridRef}>
          {visible.map((manager) => <div className="settings-manager-tile" key={manager.id} data-list-item>
            <span className={`settings-manager-status ${manager.available ? "is-available" : ""}`}><CheckCircleIcon size={16} weight={manager.available ? "fill" : "regular"} /></span>
            <div><strong>{manager.name}</strong><small>{manager.scope}</small></div>
            <span className="settings-manager-version">{manager.version || (manager.available ? "available" : "not installed")}</span>
          </div>)}
          {!visible.length && <p className="settings-no-managers">No package managers detected. Try a rescan.<span className="motion-pulse-dots" aria-hidden="true">···</span></p>}
        </div>
        <button className="settings-show-all" onClick={() => setShowAll(!showAll)}>{showAll ? "Show available only" : `Show all ${managers.length} supported managers`}</button>
      </LiquidPanel>

      {windowsApp && (
        <LiquidPanel className="settings-uninstall-panel" accent="cyan">
          <div className="settings-section-top">
            <div>
              <span className="section-kicker">Remove application</span>
              <h3>Uninstall DistroMigrator</h3>
              <p>Close this app and open the Windows uninstaller. Your exported backups and migrated applications stay on your computer.</p>
            </div>
            <button className="button button-quiet settings-uninstall-button" onClick={() => void handleUninstall()} disabled={uninstallBusy}>
              <TrashIcon size={15} weight="bold" /> {uninstalling ? "Opening uninstaller…" : "Uninstall DistroMigrator"}
            </button>
          </div>
          {uninstallError && <p className="settings-uninstall-error" role="alert">{uninstallError}</p>}
        </LiquidPanel>
      )}

      <div className="settings-info-grid">
        <LiquidPanel className="settings-info-panel" accent="cyan"><div>
          <span className="settings-info-icon" data-amb="sway"><FileMdIcon size={17} /></span>
          <h3>Portable backup</h3>
          <p>Readable Markdown with versioned metadata and selected configuration files.</p>
          <span>schema v2 · utf-8 · v1 import supported</span>
        </div></LiquidPanel>
        <LiquidPanel className="settings-info-panel" accent="mint"><div>
          <span className="settings-info-icon" data-amb="sway"><ShieldCheckIcon size={17} /></span>
          <h3>Review before install</h3>
          <p>Scans are read-only. Package installation shows a preview before changing the host.</p>
          <span>local processing</span>
        </div></LiquidPanel>
      </div>
    </div>
  );
}
