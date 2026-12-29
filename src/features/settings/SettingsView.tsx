import { useRef, useState } from "react";
import { ArrowClockwiseIcon, CheckCircleIcon, FileMdIcon, ShieldCheckIcon } from "@phosphor-icons/react";
import type { SystemInfo } from "../../types";
import type { useUpdater } from "../../hooks/useUpdater";
import type { RequirementsState } from "../../hooks/useRequirements";
import { LiquidPanel } from "../liquid-edges/LiquidPanel";
import { exportActivityLog } from "../../lib/tauri";
import type { ActivityRecord } from "../dynamic-island/DynamicIslandContext";
import { RequirementsPanel } from "./RequirementsPanel";
import { useStaggerIn } from "../motion/useStaggerIn";
import { Doodle, Person } from "../../figures/Figure";
import { useI18n } from "../../i18n/I18nContext";

type Updater = ReturnType<typeof useUpdater>;

export function SettingsView({
  system,
  onRescan,
  updater,
  requirements,
  activities,
}: {
  system: SystemInfo | null;
  onRescan: () => void;
  updater: Updater;
  requirements: RequirementsState;
  activities: ActivityRecord[];
}) {
  const { t } = useI18n();
  const [exportingLog, setExportingLog] = useState(false);
  const [logMessage, setLogMessage] = useState<string | null>(null);
  const [showAll, setShowAll] = useState(false);

  const handleExportLog = async () => {
    setExportingLog(true);
    setLogMessage(null);
    try {
      const path = await exportActivityLog(activities, system, updater.version);
      setLogMessage(path ? `Saved activity log to ${path}` : "Log export cancelled.");
    } catch (cause) {
      setLogMessage(`Could not export log: ${cause instanceof Error ? cause.message : String(cause)}`);
    } finally {
      setExportingLog(false);
    }
  };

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

  return (
    <div className="view-stack settings-view settings-redesign">
      <header className="settings-heading">
        <div>
          <span className="section-kicker">{t("Preferences and diagnostics")}</span>
          <h2>{t("Settings")}</h2>
          <p>{t("Keep your workspace current and see what this machine supports.")}</p>
        </div>
        <div className="heading-doodles" aria-hidden="true" data-amb="group">
          <Person hat="bow" pose="wave" size={44} />
          <Doodle kind="check" size={30} />
        </div>
      </header>

      <RequirementsPanel requirements={requirements} />

      <LiquidPanel className="settings-info-panel settings-log-panel" accent="violet">
        <div className="settings-log-content">
          <span className="settings-info-icon"><FileMdIcon size={17} /></span>
          <div>
            <span className="section-kicker">{t("Diagnostics")}</span>
            <h3>{t("Export activity log")}</h3>
            <p>
              Save the last {activities.length} operation messages from this app profile. The file may
              include package names or local paths; review it before sharing.
            </p>
            {logMessage && <p className="settings-log-result" role="status">{logMessage}</p>}
          </div>
          <button className="button button-quiet" onClick={() => void handleExportLog()} disabled={exportingLog}>
            {exportingLog ? t("Preparing…") : t("Export Markdown")}
          </button>
        </div>
      </LiquidPanel>

      <LiquidPanel className="settings-manager-panel" accent="mint">
        <div className="settings-section-top">
          <div>
            <span className="section-kicker">{t("This machine")}</span>
            <h3>{t("Package managers")} <span>{available} available</span></h3>
          </div>
          <button className="button button-quiet" onClick={onRescan}>
            <ArrowClockwiseIcon size={14} weight="bold" className={!managers.length ? "is-spinning" : ""} /> {t("Rescan")}
          </button>
        </div>
        <div className="settings-manager-grid" ref={managerGridRef}>
          {visible.map((manager) => (
            <div className="settings-manager-tile" key={manager.id} data-list-item>
              <span className={`settings-manager-status ${manager.available ? "is-available" : ""}`}>
                <CheckCircleIcon size={16} weight={manager.available ? "fill" : "regular"} />
              </span>
              <div>
                <strong>{manager.name}</strong>
                <small>{manager.scope}</small>
              </div>
              <span className="settings-manager-version">
                {manager.version || (manager.available ? "available" : "not installed")}
              </span>
            </div>
          ))}
          {!visible.length && (
            <p className="settings-no-managers">
              No package managers detected. Try a rescan.<span className="motion-pulse-dots" aria-hidden="true">···</span>
            </p>
          )}
        </div>
        <button className="settings-show-all" onClick={() => setShowAll(!showAll)}>
          {showAll ? t("Show available only") : `Show all ${managers.length} supported managers`}
        </button>
      </LiquidPanel>

      <div className="settings-info-grid">
        <LiquidPanel className="settings-info-panel" accent="cyan">
          <div>
            <span className="settings-info-icon" data-amb="sway"><FileMdIcon size={17} /></span>
            <h3>{t("Portable backup")}</h3>
            <p>Readable Markdown with versioned metadata and selected configuration files.</p>
            <span>schema v2 · utf-8 · v1 import supported</span>
          </div>
        </LiquidPanel>
        <LiquidPanel className="settings-info-panel" accent="mint">
          <div>
            <span className="settings-info-icon" data-amb="sway"><ShieldCheckIcon size={17} /></span>
            <h3>{t("Review before install")}</h3>
            <p>Scans are read-only. Package installation shows a preview before changing the host.</p>
            <span>local processing</span>
          </div>
        </LiquidPanel>
      </div>
    </div>
  );
}
