import { ArrowRightIcon, CheckCircleIcon, ExportIcon, FileArrowDownIcon, PackageIcon } from "@phosphor-icons/react";
import type { ScanResult, SystemInfo } from "../../types";
import { LiquidPanel } from "../liquid-edges/LiquidPanel";

export type AppView = "overview" | "scan" | "restore" | "settings";

export function Overview({ system, scan, onNavigate }: {
  system: SystemInfo | null;
  scan: ScanResult | null;
  onNavigate: (view: AppView) => void;
}) {
  const host = system?.distro?.name ?? system?.os ?? "Your computer";
  const managers = system?.packageManagers.filter((manager) => manager.available) ?? [];
  const configCount = scan?.dotfiles.reduce((count, backup) => count + backup.entries.length, 0) ?? 0;

  return (
    <div className="view-stack overview-view">
      <section className="overview-intro">
        <div>
          <span className="section-kicker">Your migration workspace</span>
          <h2>Take your setup with you.</h2>
          <p>Capture installed apps and configuration in a readable backup. Review the install plan on the destination machine.</p>
        </div>
        <span className="overview-model" role="img" aria-label="Two connected tiles representing a migration" />
      </section>

      <div className="overview-actions">
        <button className="overview-action" onClick={() => onNavigate("scan")}>
          <span className="overview-action-icon"><ExportIcon size={22} weight="bold" /></span>
          <span className="overview-action-copy"><small>01 · Create backup</small><strong>Scan this machine</strong><span>Find packages and export a portable Markdown file.</span></span>
          <ArrowRightIcon size={20} weight="bold" />
        </button>
        <button className="overview-action" onClick={() => onNavigate("restore")}>
          <span className="overview-action-icon"><FileArrowDownIcon size={22} weight="bold" /></span>
          <span className="overview-action-copy"><small>02 · Restore setup</small><strong>Import a backup</strong><span>Map packages, inspect commands, then install.</span></span>
          <ArrowRightIcon size={20} weight="bold" />
        </button>
      </div>

      <div className="stat-strip">
        <div><span>Host</span><strong className="stat-host">{host}</strong></div>
        <div><span>Available managers</span><strong>{managers.length}</strong></div>
        <div><span>Packages scanned</span><strong>{scan?.packages.length ?? "—"}</strong></div>
        <div><span>Config files</span><strong>{scan ? configCount : "—"}</strong></div>
      </div>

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
