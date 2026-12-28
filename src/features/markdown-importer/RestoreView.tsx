import { useEffect, useMemo, useRef, useState } from "react";
import {
  ArrowRightIcon,
  ArrowClockwiseIcon,
  CheckCircleIcon,
  FileArrowDownIcon,
  TerminalWindowIcon,
  WarningCircleIcon,
} from "@phosphor-icons/react";
import type { BackupDocument, CommandPreview, RestoreItem, SystemInfo } from "../../types";
import { cancelInstallation, extractConfiguration, importBackup, isNative, parseBackup, prepareRestore, previewInstall } from "../../lib/tauri";
import { useDynamicIsland } from "../dynamic-island/DynamicIslandContext";
import { useInstallRunner } from "../installer/useInstallRunner";
import { LiquidCard, LiquidPanel } from "../liquid-edges/LiquidPanel";
import { RestorePipelineFigure } from "../motion/RestorePipelineFigure";
import { useStaggerIn } from "../motion/useStaggerIn";
import { CompleteCheck, useKeyedOneShot } from "../../motion/useCompletion";
import { spawnDone } from "../../motion/confetti";
import { Bubble, Doodle, Person } from "../../figures/Figure";

function itemKey(item: RestoreItem) {
  return `${item.sourceManager}:${item.originalName}`;
}

export function RestoreView({ targetSystem }: { targetSystem: SystemInfo | null }) {
  const island = useDynamicIsland();
  const runInstall = useInstallRunner();
  const [document, setDocument] = useState<BackupDocument | null>(null);
  const [items, setItems] = useState<RestoreItem[]>([]);
  const [warnings, setWarnings] = useState<string[]>([]);
  const [commands, setCommands] = useState<CommandPreview[]>([]);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [importing, setImporting] = useState(false);
  const [extracting, setExtracting] = useState(false);
  const [checkingInstalled, setCheckingInstalled] = useState(false);
  const [installing, setInstalling] = useState<string | null>(null);
  const [importedAt, setImportedAt] = useState(0);
  const [installedAt, setInstalledAt] = useState(0);
  const [doneManagers, setDoneManagers] = useState<Set<string>>(new Set());
  const installLock = useRef(false);
  const activeJobId = useRef<string | null>(null);
  const installButtons = useRef<Record<string, HTMLButtonElement | null>>({});
  const importDone = useKeyedOneShot(importedAt || null);
  const installDone = useKeyedOneShot(installedAt || null);
  const phase = importing || installing ? "busy" : document ? "done" : "idle";
  const groupsRef = useRef<HTMLDivElement>(null);
  useStaggerIn(groupsRef, "[data-list-item]", {
    deps: [items.length],
    y: 4,
    scale: 1,
    duration: 0.3,
    stagger: 0.02,
    max: 12,
  });

  const handleImport = async () => {
    if (installLock.current) return;
    setImporting(true);
    const id = island.push({
      id: "restore-import",
      kind: "progress",
      title: "Reading Markdown backup",
      message: "Validating metadata and package blocks…",
      progress: 0.3,
      progressLabel: "30%",
    });
    try {
      const file = await importBackup();
      if (!file) {
        island.update(id, { kind: "info", title: "Import cancelled", message: "No backup was opened." });
        return;
      }
      const parsed = await parseBackup(file.content);
      if (!targetSystem) throw new Error("Wait for system detection before importing a backup.");
      const preview = await prepareRestore(parsed, targetSystem);
      setDocument(parsed);
      setItems(preview.items);
      setWarnings(preview.warnings);
      setSelected(new Set(preview.items.filter((item) => item.supported && item.selected).map(itemKey)));
      setCommands([]);
      setDoneManagers(new Set());
      setInstalledAt(0);
      setImportedAt(Date.now());
      island.update(id, {
        kind: "success",
        title: "Dry-run ready",
        message: `${preview.items.length} packages mapped for ${targetSystem.distro?.name ?? targetSystem.os}.`,
        progress: 1,
        progressLabel: "100%",
      });
    } catch (error) {
      island.update(id, {
        kind: "error",
        title: "Could not import backup",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setImporting(false);
    }
  };

  useEffect(() => {
    if (!items.length) {
      setCommands([]);
      return;
    }
    const groups = new Map<string, string[]>();
    for (const item of items) {
      if (!item.supported || item.installed === true || !selected.has(itemKey(item))) continue;
      const names = groups.get(item.targetManager) ?? [];
      if (!names.includes(item.targetName)) names.push(item.targetName);
      groups.set(item.targetManager, names);
    }
    let cancelled = false;
    Promise.all(
      [...groups.entries()].map(async ([manager, packages]) => previewInstall(manager, packages)),
    )
      .then((previews) => {
        if (!cancelled) setCommands(previews.flat());
      })
      .catch(() => {
        if (!cancelled) setCommands([]);
      });
    return () => {
      cancelled = true;
    };
  }, [items, selected]);

  const grouped = useMemo(() => {
    const map = new Map<string, RestoreItem[]>();
    for (const item of items) {
      const key = item.targetManager || "unavailable";
      const group = map.get(key) ?? [];
      group.push(item);
      map.set(key, group);
    }
    return [...map.entries()];
  }, [items]);

  const toggle = (item: RestoreItem) => {
    if (!item.supported || item.installed === true || installing !== null || checkingInstalled) return;
    const key = itemKey(item);
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const installGroup = async (manager: string) => {
    if (installLock.current) return;
    const packages = [...new Set(items
      .filter((item) => item.supported && item.installed !== true && item.targetManager === manager && selected.has(itemKey(item)))
      .map((item) => item.targetName))];
    if (!packages.length) return;
    installLock.current = true;
    const jobId = `install-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
    activeJobId.current = jobId;
    setDoneManagers((current) => {
      const next = new Set(current);
      next.delete(manager);
      return next;
    });
    setInstalling(manager);
    try {
      const result = await runInstall(manager, packages, jobId);
      const verified = new Set(result.verifiedPackages);
      const verifiedKeys = new Set(items.filter((item) => item.targetManager === manager && verified.has(item.targetName)).map(itemKey));
      setItems((current) => current.map((item) => verifiedKeys.has(itemKey(item)) ? { ...item, installed: true, selected: false } : item));
      setSelected((current) => new Set([...current].filter((key) => !verifiedKeys.has(key))));
      if (!result.succeeded) return;
      setDoneManagers((current) => new Set(current).add(manager));
      setInstalledAt(Date.now());
      const rect = installButtons.current[manager]?.getBoundingClientRect();
      if (rect) spawnDone(rect.left + rect.width / 2, rect.top + rect.height / 2);
    } catch {
      // The install runner reports the error in the status island.
    } finally {
      installLock.current = false;
      activeJobId.current = null;
      setInstalling(null);
    }
  };

  const refreshInstalled = async () => {
    if (!document || !targetSystem || checkingInstalled || installLock.current) return;
    setCheckingInstalled(true);
    try {
      const preview = await prepareRestore(document, targetSystem);
      setItems(preview.items);
      setWarnings(preview.warnings);
      const eligible = new Set(preview.items.filter((item) => item.supported && item.installed !== true).map(itemKey));
      setSelected((current) => new Set([...current].filter((key) => eligible.has(key))));
    } catch (error) {
      island.push({ kind: "error", title: "Could not check installed apps", message: error instanceof Error ? error.message : String(error) });
    } finally { setCheckingInstalled(false); }
  };

  const extractFiles = async () => {
    if (!document || extracting) return;
    setExtracting(true);
    try {
      const path = await extractConfiguration(document);
      if (path) island.push({ kind: "success", title: "Configuration extracted", message: `Files were written to ${path}. Review them before applying settings.` });
    } catch (error) {
      island.push({ kind: "error", title: "Could not extract configuration", message: error instanceof Error ? error.message : String(error) });
    } finally { setExtracting(false); }
  };

  return (
    <div className="view-stack restore-view" data-phase={phase}>
      <section className="view-heading">
        <div>
          <span className="section-kicker">Import and restore</span>
          <h2>Review every package before it touches the system.</h2>
          <p>Compare the backup with this machine. Already installed apps are marked and skipped; select the remaining packages to restore.</p>
        </div>
        <div className="heading-doodles" aria-hidden="true" data-amb="group">
          <Doodle kind="doc" size={38} />
          <Doodle kind="arrow" size={28} className="heading-doodles-arrow" />
          <Doodle kind="terminal" size={40} />
        </div>
      </section>

      <LiquidPanel className="import-panel" accent="violet">
        <RestorePipelineFigure activeStage={document ? 2 : 0} idle={!document} success={!!document} phase={phase} complete={importDone} className="import-pipeline-figure" />
        <div className="import-panel-grid">
          <div className="import-illustration" aria-hidden="true">
            <Person hat="bucket" accessory="bag" pose="reach" size={58} />
            <span className="file-sheet"><FileArrowDownIcon size={22} weight="bold" /></span>
            <span className="import-flow"><ArrowRightIcon size={16} weight="bold" /></span>
            <span className="terminal-sheet"><TerminalWindowIcon size={22} weight="bold" /></span>
          </div>
          <div className="import-copy">
            <h3>{document ? (document.metadata.schemaVersion === 2 ? "Backup loaded and integrity checked" : "Legacy backup loaded") : "Open a DistroMigrator backup"}</h3>
            <p>
              {document
                ? `Created ${new Date(document.metadata.exportedAt).toLocaleString()} on ${document.metadata.sourceSystem.distro?.name ?? document.metadata.sourceSystem.os}.`
                : "Choose a .md file exported by DistroMigrator. A dry-run appears before any package manager runs."}
            </p>
          </div>
          <button className="button button-primary" onClick={handleImport} disabled={importing || checkingInstalled || installing !== null}>
            <FileArrowDownIcon size={15} weight="bold" /> {importing ? "Checking backup and installed apps…" : document ? "Choose another backup" : "Import Markdown"}
          </button>
        </div>
      </LiquidPanel>

      {document && (
        <>
          <div className="restore-summary scroll-settle">
            <div><span>Source packages</span><strong className={importDone ? "is-tally-bump" : ""}>{items.length}</strong></div>
            <div><span>Selected</span><strong className={importDone ? "is-tally-bump" : ""}>{selected.size}</strong></div>
            <div><span>Already installed</span><strong>{items.filter((item) => item.installed === true).length}</strong></div>
            <div><span>Config files</span><strong className={importDone ? "is-tally-bump" : ""}>{document.dotfiles.reduce((count, backup) => count + backup.entries.length, 0)}</strong></div>
          </div>
          {warnings.length > 0 && (
            <div className="scan-warnings" role="status">
              {warnings.map((warning) => <p key={warning}><WarningCircleIcon size={16} /> {warning}</p>)}
            </div>
          )}
          {document.dotfiles.some((backup) => backup.entries.length > 0) && (
            <p className="restore-config-note">
              <Doodle kind="folder" size={18} />
              Configuration contents can be extracted to a new folder for review. Applying them to applications remains manual.
              {isNative && <button className="button button-small" type="button" onClick={extractFiles} disabled={extracting || installing !== null}>{extracting ? "Extracting…" : "Extract config files"}</button>}
            </p>
          )}

          <LiquidPanel className="restore-preview-panel" accent="mint">
            <div className="panel-heading">
              <div>
                <span className="section-kicker">Dry-run preview</span>
                <h3>Package mapping</h3>
              </div>
              <div className="restore-preview-marks">
                <button className="button button-small" type="button" onClick={() => void refreshInstalled()} disabled={!isNative || checkingInstalled || installing !== null || importing}><ArrowClockwiseIcon size={14} /> {checkingInstalled ? "Checking…" : "Check installed apps"}</button>
                {document && <CompleteCheck on={importDone} />}
                {document && <span className={`complete-stamp${importDone ? " is-shown" : ""}`}>validated</span>}
                <CheckCircleIcon size={22} weight="bold" />
              </div>
            </div>

            {items.length === 0 ? (
              <div className="empty-state">
                <WarningCircleIcon size={30} weight="bold" />
                <h3>No installable packages found</h3>
                <p>The backup may be empty, or its package manager is not available on this system.</p>
              </div>
            ) : (
              <div className="restore-groups" ref={groupsRef} data-complete={importDone ? "true" : undefined}>
                {grouped.map(([manager, group]) => (
                  <div className={`restore-group${doneManagers.has(manager) ? " is-done" : ""}${doneManagers.has(manager) && installDone ? " is-done-glow" : ""}`} key={manager}>
                    <div className="restore-group-heading">
                      <span className="manager-name">{manager}</span>
                      <span>{group.filter((item) => selected.has(itemKey(item))).length} selected</span>
                      {doneManagers.has(manager) && <CompleteCheck on={installDone} size={16} />}
                      {installing === manager && <button className="button button-small" type="button" onClick={() => { if (activeJobId.current) void cancelInstallation(activeJobId.current).catch((error) => island.push({ kind: "error", title: "Could not cancel installation", message: error instanceof Error ? error.message : String(error) })); }}>Cancel installation</button>}
                      {manager !== "unavailable" && (
                        <button
                          ref={(node) => { installButtons.current[manager] = node; }}
                          className={`button button-small button-primary${doneManagers.has(manager) && installDone ? " is-button-done" : ""}${importDone ? " is-focus-ring" : ""}`}
                          onClick={() => installGroup(manager)}
                          disabled={!isNative || checkingInstalled || installing !== null || !group.some((item) => item.installed !== true && selected.has(itemKey(item)))}
                        >
                          <ArrowRightIcon size={13} weight="bold" />
                          {installing === manager ? "Installing…" : isNative ? `Install with ${manager}` : "Desktop app required"}
                        </button>
                      )}
                    </div>
                    <div className="restore-items">
                      {group.map((item) => {
                        const key = itemKey(item);
                        const checked = selected.has(key);
                        return (
                          <label className={`restore-item ${!item.supported ? "is-unsupported" : ""} ${item.installed === true ? "is-installed" : ""}`} key={key} data-list-item>
                            <input
                              type="checkbox"
                              checked={checked}
                              disabled={!item.supported || item.installed === true || installing !== null || checkingInstalled}
                              onChange={() => toggle(item)}
                            />
                            <span className="custom-check">{checked && <CheckCircleIcon size={13} weight="bold" />}</span>
                            <span className="restore-item-main">
                              <span className="restore-package-name">
                                {item.originalName}
                                {item.targetName !== item.originalName && <ArrowRightIcon size={11} weight="bold" />}
                                <strong>{item.targetName}</strong>
                              </span>
                              <span className="restore-warning">
                                {item.warning ?? "Name retained; the package manager checks availability at install."}
                              </span>
                              <span className={`restore-install-status ${item.installed === true ? "is-installed" : ""}`}>
                                {item.installed === true ? "✓ Already installed — skipped" : item.installed === false ? "Not detected in current inventory" : "Installation status not verified"}
                              </span>
                            </span>
                          </label>
                        );
                      })}
                    </div>
                  </div>
                ))}
              </div>
            )}

            <div className="restore-hint">
              <Person hat="beanie" pose="wave" size={34} />
              <Bubble>Check every mapping before you install</Bubble>
            </div>
          </LiquidPanel>

          {isNative && commands.length > 0 && (
            <LiquidCard accent="rose" className="command-preview-card">
              <span className="section-kicker">Command preview</span>
              <h3>Exactly what will run</h3>
              {commands.map((command, index) => (
                <code className="command-line" key={`${command.display}-${index}`}>{command.display}</code>
              ))}
              <p className="command-note">Arguments are validated and passed directly to the package manager — never through a shell.</p>
            </LiquidCard>
          )}
        </>
      )}
    </div>
  );
}
