import { useState } from "react";
import { ArrowRightIcon, CheckCircleIcon, ExportIcon, FileArrowDownIcon, PackageIcon, ShieldCheckIcon } from "@phosphor-icons/react";
import type { BackupHistoryEntry, ScanResult, SystemInfo } from "../../types";
import { isNative, verifyBackupHistory } from "../../lib/tauri";
import { LiquidPanel } from "../liquid-edges/LiquidPanel";
import { useI18n } from "../../i18n/I18nContext";

export type AppView = "overview" | "scan" | "restore" | "versions" | "settings";

export function Overview({ system, scan, history, onNavigate }: {
  system: SystemInfo | null;
  scan: ScanResult | null;
  history: BackupHistoryEntry[];
  onNavigate: (view: AppView) => void;
}) {
  const { t } = useI18n();
  const [verification, setVerification] = useState<Record<string, { busy?: boolean; message: string; ok: boolean; warning?: boolean }>>({});
  const host = system?.distro?.name ?? system?.os ?? "Your computer";
  const managers = system?.packageManagers.filter((manager) => manager.available) ?? [];
  const configCount = scan?.dotfiles.reduce((count, backup) => count + backup.entries.length, 0) ?? 0;

  const verify = async (entry: BackupHistoryEntry) => {
    setVerification((current) => ({ ...current, [entry.id]: { busy: true, ok: false, message: "Checking backup file…" } }));
    try {
      const result = await verifyBackupHistory(entry.path);
      setVerification((current) => ({ ...current, [entry.id]: { ok: true, warning: !result.verified, message: result.message } }));
    } catch (error) {
      setVerification((current) => ({ ...current, [entry.id]: { ok: false, message: error instanceof Error ? error.message : String(error) } }));
    }
  };

  return (
    <div className="view-stack overview-view">
      <section className="overview-intro">
        <div>
          <span className="section-kicker">{t("Your migration workspace")}</span>
          <h2>{t("Take your setup with you.")}</h2>
          <p>{t("Capture installed apps and configuration in a readable backup. Review the install plan on the destination machine.")}</p>
        </div>
        <span className="overview-model" role="img" aria-label="Two connected tiles representing a migration" />
      </section>

      <div className="overview-actions">
        <button className="overview-action" onClick={() => onNavigate("scan")}>
          <span className="overview-action-icon"><ExportIcon size={22} weight="bold" /></span>
          <span className="overview-action-copy"><small>{t("01 · Create backup")}</small><strong>{t("Scan this machine")}</strong><span>{t("Find packages and export a portable Markdown file.")}</span></span>
          <ArrowRightIcon size={20} weight="bold" />
        </button>
        <button className="overview-action" onClick={() => onNavigate("restore")}>
          <span className="overview-action-icon"><FileArrowDownIcon size={22} weight="bold" /></span>
          <span className="overview-action-copy"><small>{t("02 · Restore setup")}</small><strong>{t("Import a backup")}</strong><span>{t("Map packages, inspect commands, then install.")}</span></span>
          <ArrowRightIcon size={20} weight="bold" />
        </button>
      </div>

      <div className="stat-strip">
        <div><span>{t("Host")}</span><strong className="stat-host">{host}</strong></div>
        <div><span>{t("Available managers")}</span><strong>{managers.length}</strong></div>
        <div><span>{t("Packages scanned")}</span><strong>{scan?.packages.length ?? "—"}</strong></div>
        <div><span>{t("Config files")}</span><strong>{scan ? configCount : "—"}</strong></div>
      </div>

      {isNative && <LiquidPanel className="backup-history-panel" accent="violet">
        <div className="panel-heading">
          <div><span className="section-kicker">Backup history</span><h3>Your saved snapshots</h3></div>
          <span className="detected-count"><ShieldCheckIcon size={16} /> {history.length} saved</span>
        </div>
        {history.length ? <div className="backup-history-list">
          {history.slice(0, 8).map((entry) => {
            const state = verification[entry.id];
            const filename = entry.path.replaceAll("\\", "/").split("/").pop() || entry.path;
            return <div className="backup-history-row" key={entry.id}>
              <span className={`backup-history-mark${state?.ok && !state.warning ? " is-valid" : ""}${state?.warning ? " is-warning" : ""}`}><FileArrowDownIcon size={17} weight="bold" /></span>
              <span className="backup-history-file"><strong title={entry.path}>{filename}</strong><small>{new Date(entry.savedAt).toLocaleString()} · {entry.packageCount} packages · {entry.configurationCount} config files</small>{state && <small className={state.warning ? "backup-verify-warning" : state.ok ? "backup-verify-ok" : "backup-verify-error"} role="status">{state.message}</small>}</span>
              <button className="button button-quiet" onClick={() => void verify(entry)} disabled={state?.busy}>{state?.busy ? "Verifying…" : "Verify file"}</button>
            </div>;
          })}
        </div> : <div className="backup-history-empty"><span>No saved backups yet.</span><button className="button button-quiet" onClick={() => onNavigate("scan")}>Create your first backup <ArrowRightIcon size={14} /></button></div>}
        <p className="backup-history-footnote">History stores file locations and counts. Verification reads the selected backup file and checks its structure and integrity.</p>
      </LiquidPanel>}

      <LiquidPanel className="toolchain-panel" accent="cyan">
        <div className="panel-heading">
          <div><span className="section-kicker">Local inventory</span><h3>Ready on this machine</h3></div>
          <span className="detected-count"><PackageIcon size={16} /> {system?.tools.length ?? 0} tools</span>
        </div>
        {system?.tools.length ? (
          <div className="tool-list">
            {system.tools.map((tool) => (
              <div className="tool-row" key={tool.id}>
                <span className="tool-mark">{tool.name.slice(0, 1)}</span>
                <span className="tool-name">{tool.name}</span>
                <span className="tool-version">{tool.version}</span>
                <CheckCircleIcon className="tool-check" size={16} weight="fill" aria-label="Detected" />
              </div>
            ))}
          </div>
        ) : <p className="empty-inline">System detection is in progress. Your available tools will appear here.</p>}
      </LiquidPanel>
    </div>
  );
}
