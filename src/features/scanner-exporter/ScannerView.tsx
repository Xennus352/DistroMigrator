import { useDeferredValue, useMemo, useRef, useState } from "react";
import {
  ExportIcon,
  FileArrowDownIcon,
  FolderOpenIcon,
  MagnifyingGlassIcon,
  ScanIcon,
  TrashIcon,
} from "@phosphor-icons/react";
import type { ScanResult } from "../../types";
import { chooseFiles, chooseFolder, createBackupMarkdown, isNative, recordBackupHistory, saveBackup } from "../../lib/tauri";
import type { BackupHistoryEntry } from "../../types";
import { useDynamicIsland } from "../dynamic-island/DynamicIslandContext";
import { LiquidCard, LiquidPanel } from "../liquid-edges/LiquidPanel";
import { ScanRadarFigure } from "../motion/ScanRadarFigure";
import { useStaggerIn } from "../motion/useStaggerIn";
import { CompleteCheck, CountUp, useKeyedOneShot } from "../../motion/useCompletion";
import { spawnDone } from "../../motion/confetti";
import { Crew, Doodle, Person } from "../../figures/Figure";

function basename(path: string) {
  const parts = path.replaceAll("\\", "/").split("/").filter(Boolean);
  return parts[parts.length - 1] ?? path;
}

export function ScannerView({
  scan,
  scanning,
  onScan,
  onHistoryUpdate,
}: {
  scan: ScanResult | null;
  scanning: boolean;
  onScan: (paths: string[]) => Promise<ScanResult>;
  onHistoryUpdate: (entries: BackupHistoryEntry[]) => void;
}) {
  const island = useDynamicIsland();
  const [paths, setPaths] = useState<string[]>([]);
  const [query, setQuery] = useState("");
  const [manager, setManager] = useState("all");
  const [exporting, setExporting] = useState(false);
  const [scanCompletedAt, setScanCompletedAt] = useState(0);
  const [exportedAt, setExportedAt] = useState(0);
  const [flyFrom, setFlyFrom] = useState<{ x: number; y: number } | null>(null);
  const scanButtonRef = useRef<HTMLButtonElement>(null);
  const exportButtonRef = useRef<HTMLButtonElement>(null);
  const scanDone = useKeyedOneShot(scanCompletedAt || null);
  const exportDone = useKeyedOneShot(exportedAt || null);
  const phase = scanning || exporting ? "busy" : scan ? "done" : "idle";
  const deferredQuery = useDeferredValue(query);

  const managers = useMemo(
    () => [...new Set(scan?.packages.map((item) => item.manager) ?? [])],
    [scan?.packages],
  );
  const filteredPackages = useMemo(() => {
    const normalized = deferredQuery.trim().toLowerCase();
    return (scan?.packages ?? []).filter(
      (item) =>
        (manager === "all" || item.manager === manager) &&
        (!normalized || item.name.toLowerCase().includes(normalized)),
    );
  }, [scan?.packages, manager, deferredQuery]);

  const tableRef = useRef<HTMLDivElement>(null);
  useStaggerIn(tableRef, "[data-list-item]", {
    deps: [scan?.packages.length ?? 0, manager],
    y: 4,
    scale: 1,
    duration: 0.3,
    stagger: 0.008,
    max: 12,
  });

  const addPaths = async (kind: "files" | "folder") => {
    try {
      const selected = kind === "files" ? await chooseFiles() : await chooseFolder();
      setPaths((current) => [...new Set([...current, ...selected])]);
      if (selected.length) {
        island.push({
          kind: "info",
          title: "Configuration paths selected",
          message: `${selected.length} path${selected.length === 1 ? "" : "s"} ready for the next scan.`,
        });
      }
    } catch (error) {
      island.push({
        kind: "error",
        title: "Could not select paths",
        message: error instanceof Error ? error.message : String(error),
      });
    }
  };

  const runScan = async () => {
    const id = island.push({
      id: "package-scan",
      kind: "progress",
      title: "Scanning installed software",
      message: "Reading explicit package manifests…",
      progress: 0.18,
      progressLabel: "18%",
    });
    try {
      const result = await onScan(paths);
      setScanCompletedAt(Date.now());
      const rect = scanButtonRef.current?.getBoundingClientRect();
      if (rect) spawnDone(rect.left + rect.width / 2, rect.top + rect.height / 2);
      island.update(id, {
        kind: "success",
        title: "System scan complete",
        message: `${result.packages.length} packages and ${result.system.tools.length} toolchains detected.`,
        progress: 1,
        progressLabel: "100%",
      });
    } catch (error) {
      island.update(id, {
        kind: "error",
        title: "System scan failed",
        message: error instanceof Error ? error.message : String(error),
        progress: 0,
      });
    }
  };

  const exportBackup = async () => {
    if (!scan) return;
    setExporting(true);
    const id = island.push({
      id: "backup-export",
      kind: "progress",
      title: "Preparing Markdown backup",
      message: "Formatting packages, tools, and selected configuration files…",
      progress: 0.42,
      progressLabel: "42%",
    });
    try {
      const markdown = await createBackupMarkdown(scan);
      const path = await saveBackup(markdown);
      if (path) {
        if (isNative) {
          try {
            const savedAt = new Date().toISOString();
            const configurationCount = scan.dotfiles.reduce((count, backup) => count + backup.entries.length, 0);
            const entries = await recordBackupHistory({
              id: `${Date.now()}-${path}`,
              path,
              savedAt,
              packageCount: scan.packages.length,
              configurationCount,
            });
            onHistoryUpdate(entries);
          } catch (historyError) {
            island.push({ kind: "error", title: "Backup saved; history could not update", message: historyError instanceof Error ? historyError.message : String(historyError) });
          }
        }
        setExportedAt(Date.now());
        const rect = exportButtonRef.current?.getBoundingClientRect();
        if (rect) {
          setFlyFrom({ x: rect.left, y: rect.top });
          spawnDone(rect.left + rect.width / 2, rect.top + rect.height / 2);
        }
      }
      island.update(id, {
        kind: path ? "success" : "info",
        title: path ? "Backup saved" : "Export cancelled",
        message: path ? `Saved to ${basename(path)}` : "No file was written.",
        progress: 1,
        progressLabel: "100%",
      });
    } catch (error) {
      island.update(id, {
        kind: "error",
        title: "Could not export backup",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setExporting(false);
    }
  };

  return (
    <div className="view-stack scanner-view" data-phase={phase}>
      {exportDone && flyFrom && (
        <span className="export-flight" style={{ left: flyFrom.x, top: flyFrom.y }} aria-hidden="true">
          <FileArrowDownIcon size={14} weight="bold" />
        </span>
      )}
      <section className="view-heading">
        <div>
          <span className="section-kicker">Scan and export</span>
          <h2>Build a portable snapshot of this machine.</h2>
          <p>Installed packages and matching configuration files are discovered together. Add other files manually.</p>
        </div>
        <div className="heading-doodles" aria-hidden="true" data-amb="group">
          <Doodle kind="folder" size={38} />
          <Doodle kind="arrow" size={28} className="heading-doodles-arrow" />
          <Doodle kind="disk" size={40} />
        </div>
      </section>

      <LiquidPanel className="scan-control-panel" accent="cyan">
        <div className="scan-control-grid">
          <div className="scan-action-block">
            <span className="scan-action-icon"><ScanIcon size={19} weight="bold" /></span>
            <div>
              <h3>Package inventory</h3>
              <p>Read the active system manager and cross-distro app stores.</p>
            </div>
          </div>
          <div className="scan-action-block">
            <span className="scan-action-icon"><FolderOpenIcon size={19} weight="bold" /></span>
            <div>
              <h3>Selected configuration</h3>
              <p>Known app settings are found automatically. Add more files or a folder.</p>
            </div>
          </div>
          <div className="scan-buttons">
            <button className="button button-quiet" onClick={() => addPaths("files")}>
              <FileArrowDownIcon size={15} weight="bold" /> Choose files
            </button>
            <button className="button button-quiet" onClick={() => addPaths("folder")}>
              <FolderOpenIcon size={15} weight="bold" /> Choose folder
            </button>
            <button ref={scanButtonRef} className={`button button-primary${scanDone ? " is-button-done" : ""}`} onClick={runScan} disabled={scanning}>
              <ScanIcon size={15} weight="bold" /> {scanning ? "Scanning…" : "Scan this machine"}
            </button>
          </div>
        </div>

        {paths.length > 0 && (
          <div className="selected-paths">
            {paths.map((path) => (
              <span className="path-chip" key={path}>
                <span title={path}>{basename(path)}</span>
                <button
                  onClick={() => setPaths((current) => current.filter((item) => item !== path))}
                  aria-label={`Remove ${path}`}
                >
                  <TrashIcon size={12} weight="bold" />
                </button>
              </span>
            ))}
          </div>
        )}
        {scan && (
          <div className="discovered-configs">
            <strong>{scan.dotfiles.reduce((count, backup) => count + backup.entries.length, 0)} configuration files found</strong>
            <span>{scan.dotfiles.length ? scan.dotfiles.map((backup) => basename(backup.sourcePath)).join(" · ") : "No matching configuration files found. Choose files to include them."}</span>
          </div>
        )}
        {scan && scan.warnings.length > 0 && (
          <div className="scan-warnings" role="status">
            <strong>Scan notes</strong>
            {scan.warnings.map((warning, index) => <span key={`${warning}-${index}`}>{warning}</span>)}
          </div>
        )}
      </LiquidPanel>

      {scanning && (
        <div className="scan-loading" role="status" aria-label="Scanning this machine">
          <span className="scan-loading-orbit" />
          <span>Reading packages and configuration files</span>
        </div>
      )}

      <div className="scan-results-grid">
        <LiquidPanel className="package-results" accent="mint" tilt={false}>
          <div className="panel-heading package-heading">
            <div>
              <span className="section-kicker">Explicit packages</span>
              <h3>
                {scan ? <><CountUp value={scan.packages.length} play /> packages found</> : "No scan yet"}
              </h3>
            </div>
            <div className="package-heading-marks">
              {scan && <CompleteCheck on={scanDone} />}
              {scan && <span className={`complete-stamp${scanDone ? " is-shown" : ""}`}>complete</span>}
              <button ref={exportButtonRef} className={`button button-primary${exportDone ? " is-button-done" : ""}${scanDone ? " is-focus-ring" : ""}`} onClick={exportBackup} disabled={!scan || exporting}>
                <ExportIcon size={15} weight="bold" /> {exporting ? "Exporting…" : exportDone ? "Exported" : "Export Markdown"}
              </button>
            </div>
          </div>

          {scan ? (
            <>
              <div className="table-tools">
                <label className="search-field">
                  <MagnifyingGlassIcon size={14} weight="bold" />
                  <input
                    value={query}
                    onChange={(event) => setQuery(event.currentTarget.value)}
                    placeholder="Filter packages"
                    aria-label="Filter packages"
                  />
                </label>
                <div className="filter-tabs" role="group" aria-label="Filter by package manager">
                  {["all", ...managers].map((candidate) => (
                    <button
                      key={candidate}
                      className={manager === candidate ? "is-active" : ""}
                      onClick={() => setManager(candidate)}
                    >
                      {candidate}
                    </button>
                  ))}
                </div>
              </div>
              <div className="package-table" ref={tableRef} data-complete={scanDone ? "true" : undefined}>
                <div className="package-table-head">
                  <span>Package</span><span>Manager</span><span>State</span>
                </div>
                {filteredPackages.slice(0, 120).map((item) => (
                  <div className="package-table-row" key={`${item.manager}-${item.name}`} data-list-item>
                    <span className="package-name-cell">{item.name}</span>
                    <span className="package-manager-cell">{item.manager}</span>
                    <span className="package-state-cell">Explicit</span>
                  </div>
                ))}
                {filteredPackages.length > 120 && (
                  <div className="table-more">Showing 120 of {filteredPackages.length} matching packages.</div>
                )}
              </div>
              <div className="restore-hint">
                <Crew />
                <span>These are the packages a Markdown backup would list.</span>
              </div>
            </>
          ) : (
            <div className="empty-state">
              <ScanRadarFigure scanning={scanning} idle={!scan} phase={phase} />
              <div className="empty-figures">
                <Person hat="top" accessory="ladder" pose="reach" size={54} />
                <Doodle kind="folder" size={36} />
              </div>
              <h3>Your inventory starts here</h3>
              <p>Run a scan to see explicitly installed packages and detected command-line tools.</p>
            </div>
          )}
        </LiquidPanel>

        <div className="scan-side-stack scroll-settle">
          <LiquidCard accent="violet" className="format-card">
            <span className="section-kicker">Portable by design</span>
            <h3>Readable Markdown, reliable metadata</h3>
            <p>Every export includes human-readable sections and machine-readable JSON blocks.</p>
            <div className="markdown-preview" aria-hidden="true">
              <span><i /> # DistroMigrator backup</span>
              <span><i /> ## System packages</span>
              <span><i /> {"<!-- machine block -->"}</span>
            </div>
          </LiquidCard>
          <LiquidCard accent="rose" className="privacy-card">
            <h3>What leaves your machine?</h3>
            <p>Nothing until you export. Matching and manually selected configuration contents stay in memory until you save a backup.</p>
          </LiquidCard>
        </div>
      </div>
    </div>
  );
}
