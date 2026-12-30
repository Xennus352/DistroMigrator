import { useCallback, useDeferredValue, useEffect, useMemo, useRef, useState } from "react";
import {
  ArrowClockwiseIcon,
  ArrowRightIcon,
  ArrowUpIcon,
  BellSimpleRingingIcon,
  CheckIcon,
  CopyIcon,
  FileArrowDownIcon,
  FunnelIcon,
  GlobeIcon,
  MagnifyingGlassIcon,
  TerminalWindowIcon,
  WarningCircleIcon,
  XIcon,
} from "@phosphor-icons/react";
import type { PackageInstallSpec, RestoreItem, SystemInfo } from "../../types";
import {
  cancelInstallation,
  extractConfiguration,
  importBackup,
  isNative,
  parseBackup,
  prepareRestore,
  previewInstall,
} from "../../lib/tauri";
import { useDynamicIsland } from "../dynamic-island/DynamicIslandContext";
import { useInstallRunner } from "../installer/useInstallRunner";
import { LiquidCard, LiquidPanel } from "../liquid-edges/LiquidPanel";
import { RestorePipelineFigure } from "../motion/RestorePipelineFigure";
import { CompleteCheck, useKeyedOneShot } from "../../motion/useCompletion";
import { spawnDone } from "../../motion/confetti";
import { Bubble, Doodle, Person } from "../../figures/Figure";
import { useI18n } from "../../i18n/I18nContext";
import {
  useRestoreState,
  type StatusFilter,
  type VersionPreference,
} from "./RestoreContext";

const INITIAL_GROUP_LIMIT = 8;
const SHOW_MORE_STEP = 12;

function itemKey(item: RestoreItem) {
  return `${item.sourceManager}:${item.originalName}`;
}

function isItemSelectable(item: RestoreItem) {
  if (!item.supported) return false;
  // Already installed items are selectable ONLY when a newer version is available to update
  if (item.installed === true) return item.updateAvailable;
  return true;
}

function itemVisualState(
  item: RestoreItem,
): "unavailable" | "aur" | "installed-latest" | "installed-updatable" | "new-updatable" | "available" {
  if (item.exclusiveOs === "This app") return "installed-latest";
  if (item.resolutionStatus === "aur-helper-required") return "aur";
  if (!item.supported || !item.targetManager) return "unavailable";
  if (item.installed === true) {
    return item.updateAvailable ? "installed-updatable" : "installed-latest";
  }
  if (item.updateAvailable) return "new-updatable";
  return "available";
}

function itemGroupKey(item: RestoreItem): string {
  if (item.exclusiveOs === "This app" || item.resolutionStatus === "self-app") {
    return "this app";
  }
  if (item.resolutionStatus === "aur-helper-required" && item.targetManager) {
    return item.targetManager;
  }
  return item.supported && item.targetManager ? item.targetManager : "unavailable";
}

export function RestoreView({ targetSystem }: { targetSystem: SystemInfo | null }) {
  const { t } = useI18n();
  const island = useDynamicIsland();
  const runInstall = useInstallRunner();
  const {
    document,
    setDocument,
    items,
    setItems,
    warnings,
    setWarnings,
    commands,
    setCommands,
    selected,
    setSelected,
    versionPrefs,
    setVersionPrefs,
    defaultVersionMode,
    setDefaultVersionMode,
    doneManagers,
    setDoneManagers,
    importedAt,
    setImportedAt,
    installedAt,
    setInstalledAt,
    searchQuery,
    setSearchQuery,
    managerFilters,
    setManagerFilters,
    statusFilters,
    setStatusFilters,
    allowOnlineLookup,
    setAllowOnlineLookup,
  } = useRestoreState();

  const [importing, setImporting] = useState(false);
  const [extracting, setExtracting] = useState(false);
  const [checkingInstalled, setCheckingInstalled] = useState(false);
  const [installing, setInstalling] = useState<string | null>(null);
  const [showFilterBox, setShowFilterBox] = useState(false);
  const [copiedCmds, setCopiedCmds] = useState(false);
  const [groupLimits, setGroupLimits] = useState<Record<string, number>>({});

  const installLock = useRef(false);
  const activeJobId = useRef<string | null>(null);
  const installButtons = useRef<Record<string, HTMLButtonElement | null>>({});
  const groupsRef = useRef<HTMLDivElement>(null);
  const groupRefs = useRef<Record<string, HTMLDivElement | null>>({});
  const importDone = useKeyedOneShot(importedAt || null);
  const installDone = useKeyedOneShot(installedAt || null);
  const deferredQuery = useDeferredValue(searchQuery);
  const phase = importing || installing ? "busy" : document ? "done" : "idle";

  const effectiveVersionMode = useCallback(
    (item: RestoreItem): VersionPreference => {
      if (item.installed === true && item.updateAvailable) return "latest";
      return versionPrefs[itemKey(item)] ?? defaultVersionMode;
    },
    [versionPrefs, defaultVersionMode],
  );

  const handleImport = async () => {
    if (installLock.current) return;
    setImporting(true);
    const id = island.push({
      id: "restore-import",
      kind: "progress",
      title: "Reading Markdown backup",
      message: "Validating metadata, converting cross-OS packages, and checking latest versions…",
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
      const preview = await prepareRestore(parsed, targetSystem, allowOnlineLookup);
      setDocument(parsed);
      setItems(preview.items);
      setWarnings(preview.warnings);
      setSelected(new Set(preview.items.filter((item) => isItemSelectable(item) && item.selected).map(itemKey)));
      setVersionPrefs({});
      setDefaultVersionMode("exact");
      setCommands([]);
      setDoneManagers(new Set());
      setGroupLimits({});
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
    const groups = new Map<string, { names: string[]; specs: PackageInstallSpec[] }>();
    for (const item of items) {
      if (!isItemSelectable(item) || !selected.has(itemKey(item))) continue;
      const entry = groups.get(item.targetManager) ?? { names: [], specs: [] };
      if (!entry.names.includes(item.targetName)) {
        const crossManager = item.sourceManager !== item.targetManager;
        const mode = crossManager ? "latest" : effectiveVersionMode(item);
        entry.names.push(item.targetName);
        entry.specs.push({
          name: item.targetName,
          version: !crossManager && mode === "exact" && item.importedVersion ? item.importedVersion : null,
          useLatest: crossManager || mode === "latest" || item.installed === true,
        });
      }
      groups.set(item.targetManager, entry);
    }
    let cancelled = false;
    Promise.all(
      [...groups.entries()].map(async ([manager, { names, specs }]) =>
        previewInstall(manager, names, specs),
      ),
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
  }, [items, selected, effectiveVersionMode, setCommands]);

  const allManagers = useMemo(() => {
    const counts = new Map<string, number>();
    for (const item of items) {
      const key = itemGroupKey(item);
      counts.set(key, (counts.get(key) ?? 0) + 1);
    }
    return [...counts.entries()].sort((a, b) => {
      if (a[0] === "unavailable") return 1;
      if (b[0] === "unavailable") return -1;
      if (a[0].startsWith("aur")) return 1;
      if (b[0].startsWith("aur")) return -1;
      return a[0].localeCompare(b[0]);
    });
  }, [items]);

  const updatesAvailableCount = useMemo(
    () => items.filter((item) => item.supported && item.updateAvailable).length,
    [items],
  );

  const filteredItems = useMemo(() => {
    const q = deferredQuery.trim().toLowerCase();
    return items.filter((item) => {
      const mgrKey = itemGroupKey(item);
      if (managerFilters.size > 0 && !managerFilters.has(mgrKey)) return false;

      if (statusFilters.size > 0) {
        const visual = itemVisualState(item);
        const matchesStatus =
          (statusFilters.has("not-installed") && item.supported && item.installed !== true) ||
          (statusFilters.has("installed-latest") && visual === "installed-latest") ||
          (statusFilters.has("update-available") && item.supported && item.updateAvailable) ||
          (statusFilters.has("convertible") && item.resolutionStatus === "convertible") ||
          (statusFilters.has("unavailable") && visual === "unavailable") ||
          (statusFilters.has("selected") && selected.has(itemKey(item)));
        if (!matchesStatus) return false;
      }

      if (q) {
        const haystack = [
          item.originalName,
          item.targetName,
          item.sourceManager,
          item.targetManager || "unavailable",
          item.importedVersion,
          item.installedVersion ?? "",
          item.latestVersion ?? "",
          item.warning ?? "",
        ]
          .join(" ")
          .toLowerCase();
        if (!haystack.includes(q)) return false;
      }
      return true;
    });
  }, [items, deferredQuery, managerFilters, statusFilters, selected]);

  const grouped = useMemo(() => {
    const map = new Map<string, RestoreItem[]>();
    for (const item of filteredItems) {
      const key = itemGroupKey(item);
      const group = map.get(key) ?? [];
      group.push(item);
      map.set(key, group);
    }
    return [...map.entries()].sort((a, b) => {
      if (a[0] === "unavailable") return 1;
      if (b[0] === "unavailable") return -1;
      if (a[0].startsWith("aur")) return 1;
      if (b[0].startsWith("aur")) return -1;
      return a[0].localeCompare(b[0]);
    });
  }, [filteredItems]);

  const toggle = (item: RestoreItem) => {
    if (!isItemSelectable(item) || installing !== null || checkingInstalled) return;
    const key = itemKey(item);
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const selectAllInstallable = () => {
    setSelected(new Set(items.filter(isItemSelectable).map(itemKey)));
  };

  const selectVisibleInstallable = () => {
    setSelected((current) => {
      const next = new Set(current);
      for (const item of filteredItems) {
        if (isItemSelectable(item)) next.add(itemKey(item));
      }
      return next;
    });
  };

  const selectUpdatable = () => {
    setSelected((current) => {
      const next = new Set(current);
      for (const item of items) {
        if (isItemSelectable(item) && item.updateAvailable) {
          next.add(itemKey(item));
        }
      }
      return next;
    });
    setVersionPrefs((current) => {
      const next = { ...current };
      for (const item of items) {
        if (item.supported && item.updateAvailable) {
          next[itemKey(item)] = "latest";
        }
      }
      return next;
    });
  };

  const unselectVisible = () => {
    const visibleKeys = new Set(filteredItems.map(itemKey));
    setSelected((current) => new Set([...current].filter((key) => !visibleKeys.has(key))));
  };

  const unselectAll = () => {
    setSelected(new Set());
  };

  const toggleManagerFilter = (mgr: string) => {
    setManagerFilters((current) => {
      const next = new Set(current);
      if (next.has(mgr)) next.delete(mgr);
      else next.add(mgr);
      return next;
    });
  };

  const toggleStatusFilter = (status: StatusFilter) => {
    setStatusFilters((current) => {
      const next = new Set(current);
      if (next.has(status)) next.delete(status);
      else next.add(status);
      return next;
    });
  };

  const clearAllFilters = () => {
    setSearchQuery("");
    setManagerFilters(new Set());
    setStatusFilters(new Set());
  };

  const installGroup = async (manager: string) => {
    if (installLock.current) return;
    const chosenItems = items.filter(
      (item) =>
        isItemSelectable(item) &&
        item.targetManager === manager &&
        selected.has(itemKey(item)),
    );
    const seen = new Set<string>();
    const packages: string[] = [];
    const specs: PackageInstallSpec[] = [];
    for (const item of chosenItems) {
      if (seen.has(item.targetName)) continue;
      seen.add(item.targetName);
      const crossManager = item.sourceManager !== item.targetManager;
      const mode = crossManager ? "latest" : effectiveVersionMode(item);
      packages.push(item.targetName);
      specs.push({
        name: item.targetName,
        version: !crossManager && mode === "exact" && item.importedVersion ? item.importedVersion : null,
        useLatest: crossManager || mode === "latest" || item.installed === true,
      });
    }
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
      const result = await runInstall(manager, packages, jobId, specs);
      const verified = new Set(result.verifiedPackages);
      const verifiedKeys = new Set(
        items
          .filter((item) => item.targetManager === manager && verified.has(item.targetName))
          .map(itemKey),
      );
      setItems((current) =>
        current.map((item) =>
          verifiedKeys.has(itemKey(item))
            ? {
                ...item,
                installed: true,
                installedVersion:
                  effectiveVersionMode(item) === "latest" && item.latestVersion
                    ? item.latestVersion
                    : item.importedVersion || item.installedVersion,
                updateAvailable: effectiveVersionMode(item) === "latest" ? false : item.updateAvailable,
                selected: false,
              }
            : item,
        ),
      );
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

  const refreshInstalled = async (overrideOnline?: boolean) => {
    if (!document || !targetSystem || checkingInstalled || installLock.current) return;
    setCheckingInstalled(true);
    try {
      const preview = await prepareRestore(
        document,
        targetSystem,
        overrideOnline ?? allowOnlineLookup,
      );
      setItems(preview.items);
      setWarnings(preview.warnings);
      const eligible = new Set(preview.items.filter(isItemSelectable).map(itemKey));
      setSelected((current) => new Set([...current].filter((key) => eligible.has(key))));
    } catch (error) {
      island.push({
        kind: "error",
        title: "Could not check installed apps",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setCheckingInstalled(false);
    }
  };

  const extractFiles = async () => {
    if (!document || extracting) return;
    setExtracting(true);
    try {
      const path = await extractConfiguration(document);
      if (path)
        island.push({
          kind: "success",
          title: "Configuration extracted",
          message: `Files were written to ${path}. Review them before applying settings.`,
        });
    } catch (error) {
      island.push({
        kind: "error",
        title: "Could not extract configuration",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setExtracting(false);
    }
  };

  const copyCommands = async () => {
    const text = commands.map((c) => c.display).join("\n");
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      setCopiedCmds(true);
      window.setTimeout(() => setCopiedCmds(false), 1800);
    } catch {
      island.push({
        kind: "error",
        title: "Copy failed",
        message: "Clipboard access was denied.",
      });
    }
  };

  const activeFilterCount =
    managerFilters.size + statusFilters.size + (searchQuery.trim() ? 1 : 0);

  return (
    <div className="view-stack restore-view" data-phase={phase}>
      <section className="view-heading">
        <div>
          <span className="section-kicker">{t("Import and restore")}</span>
          <h2>{t("Review every package before it touches the system.")}</h2>
          <p>
            {t(
              "Compare the backup with this machine. Already installed apps are marked and skipped; select the remaining packages to restore.",
            )}
          </p>
        </div>
        <div className="heading-doodles" aria-hidden="true" data-amb="group">
          <Doodle kind="doc" size={38} />
          <Doodle kind="arrow" size={28} className="heading-doodles-arrow" />
          <Doodle kind="terminal" size={40} />
        </div>
      </section>

      <LiquidPanel className="import-panel" accent="violet">
        <RestorePipelineFigure
          activeStage={document ? 2 : 0}
          idle={!document}
          success={!!document}
          phase={phase}
          complete={importDone}
          className="import-pipeline-figure"
        />
        <div className="import-panel-grid">
          <div className="import-illustration" aria-hidden="true">
            <Person hat="bucket" accessory="bag" pose="reach" size={58} />
            <span className="file-sheet">
              <FileArrowDownIcon size={22} weight="bold" />
            </span>
            <span className="import-flow">
              <ArrowRightIcon size={16} weight="bold" />
            </span>
            <span className="terminal-sheet">
              <TerminalWindowIcon size={22} weight="bold" />
            </span>
          </div>
          <div className="import-copy">
            <h3>
              {document
                ? document.metadata.schemaVersion === 2
                  ? t("Backup loaded and integrity checked")
                  : t("Legacy backup loaded")
                : t("Open a DistroMigrator backup")}
            </h3>
            <p>
              {document
                ? `Created ${new Date(document.metadata.exportedAt).toLocaleString()} on ${document.metadata.sourceSystem.distro?.name ?? document.metadata.sourceSystem.os}.`
                : t(
                    "Choose a .md file exported by DistroMigrator. A dry-run appears before any package manager runs.",
                  )}
            </p>
          </div>
          <button
            className="button button-primary"
            onClick={handleImport}
            disabled={importing || checkingInstalled || installing !== null}
          >
            <FileArrowDownIcon size={15} weight="bold" />{" "}
            {importing
              ? t("Checking backup and installed apps…")
              : document
                ? t("Choose another backup")
                : t("Import Markdown")}
          </button>
        </div>
      </LiquidPanel>

      {document && (
        <>
          {updatesAvailableCount > 0 && (
            <div className="restore-update-banner" role="status">
              <span className="restore-update-banner-copy">
                <BellSimpleRingingIcon size={18} weight="bold" />
                <strong>
                  {updatesAvailableCount} {t("Updates available")}
                </strong>
                <span>
                  Newer versions were detected in your target repositories during import. Default
                  installs stay on the imported version unless you choose latest.
                </span>
              </span>
              <div className="restore-update-banner-actions">
                <button
                  className="button button-small"
                  type="button"
                  onClick={() => {
                    setStatusFilters(new Set(["update-available"]));
                    setShowFilterBox(true);
                  }}
                >
                  Filter updates
                </button>
                <button
                  className="button button-small button-primary"
                  type="button"
                  onClick={selectUpdatable}
                >
                  <ArrowUpIcon size={13} weight="bold" /> {t("Select updates")}
                </button>
              </div>
            </div>
          )}

          <div className="restore-summary scroll-settle">
            <div>
              <span>{t("Source packages")}</span>
              <strong className={importDone ? "is-tally-bump" : ""}>{items.length}</strong>
            </div>
            <div>
              <span>{t("Selected")}</span>
              <strong className={importDone ? "is-tally-bump" : ""}>{selected.size}</strong>
            </div>
            <div>
              <span>{t("Already installed")}</span>
              <strong>{items.filter((item) => item.installed === true).length}</strong>
            </div>
            <div>
              <span>{t("Config files")}</span>
              <strong className={importDone ? "is-tally-bump" : ""}>
                {document.dotfiles.reduce((count, backup) => count + backup.entries.length, 0)}
              </strong>
            </div>
          </div>

          {warnings.length > 0 && (
            <div className="scan-warnings" role="status">
              {warnings.map((warning) => (
                <p key={warning}>
                  <WarningCircleIcon size={16} /> {warning}
                </p>
              ))}
            </div>
          )}

          {document.dotfiles.some((backup) => backup.entries.length > 0) && (
            <p className="restore-config-note">
              <Doodle kind="folder" size={18} />
              Configuration contents can be extracted to a new folder for review. Applying them to
              applications remains manual.
              {isNative && (
                <button
                  className="button button-small"
                  type="button"
                  onClick={extractFiles}
                  disabled={extracting || installing !== null}
                >
                  {extracting ? t("Extracting…") : t("Extract config files")}
                </button>
              )}
            </p>
          )}

          {commands.length > 0 && (
            <LiquidCard accent="rose" className="command-preview-card">
              <div className="command-preview-head">
                <div>
                  <span className="section-kicker">{t("Command preview")}</span>
                  <h3>{t("Exactly what will run")}</h3>
                </div>
                <button
                  type="button"
                  className="button button-small"
                  onClick={() => void copyCommands()}
                  aria-label={t("Copy commands")}
                >
                  {copiedCmds ? <CheckIcon size={14} weight="bold" /> : <CopyIcon size={14} weight="bold" />}
                  {copiedCmds ? t("Copied") : t("Copy")}
                </button>
              </div>
              {commands.map((command, index) => (
                <code className="command-line" key={`${command.display}-${index}`}>
                  {command.display}
                </code>
              ))}
              <p className="command-note">
                {t(
                  "Arguments are validated and passed directly to the package manager — never through a shell.",
                )}
              </p>
            </LiquidCard>
          )}

          <LiquidPanel className="restore-preview-panel" accent="mint">
            <div className="panel-heading restore-panel-heading">
              <div>
                <span className="section-kicker">{t("Dry-run preview")}</span>
                <h3>{t("Package mapping")}</h3>
              </div>
              <div className="restore-preview-actions">
                <button
                  className="button button-small"
                  type="button"
                  onClick={() => void refreshInstalled()}
                  disabled={!isNative || checkingInstalled || installing !== null || importing}
                >
                  <ArrowClockwiseIcon
                    size={14}
                    className={checkingInstalled ? "is-spinning" : ""}
                  />{" "}
                  {checkingInstalled ? t("Checking…") : t("Check installed apps")}
                </button>
                <button
                  className="button button-small"
                  type="button"
                  onClick={selectAllInstallable}
                  disabled={installing !== null || checkingInstalled}
                >
                  {t("Select all installable")}
                </button>
                <button
                  className="button button-small"
                  type="button"
                  onClick={selectVisibleInstallable}
                  disabled={installing !== null || checkingInstalled}
                >
                  {t("Select visible")}
                </button>
                {updatesAvailableCount > 0 && (
                  <button
                    className="button button-small"
                    type="button"
                    onClick={selectUpdatable}
                    disabled={installing !== null || checkingInstalled}
                  >
                    {t("Select updates")}
                  </button>
                )}
                <button
                  className="button button-small"
                  type="button"
                  onClick={unselectVisible}
                  disabled={installing !== null || checkingInstalled || selected.size === 0}
                >
                  {t("Unselect visible")}
                </button>
                <button
                  className="button button-small"
                  type="button"
                  onClick={unselectAll}
                  disabled={installing !== null || checkingInstalled || selected.size === 0}
                >
                  {t("Unselect all")}
                </button>
              </div>
            </div>

            <div className="restore-toolbar">
              <label className="restore-search-box">
                <MagnifyingGlassIcon size={15} weight="bold" />
                <input
                  type="search"
                  value={searchQuery}
                  onChange={(event) => setSearchQuery(event.target.value)}
                  placeholder={t("Search packages, managers, or versions…")}
                  aria-label={t("Search packages, managers, or versions…")}
                />
                {searchQuery && (
                  <button
                    type="button"
                    className="restore-search-clear"
                    onClick={() => setSearchQuery("")}
                    aria-label="Clear search"
                  >
                    <XIcon size={13} weight="bold" />
                  </button>
                )}
              </label>

              <button
                type="button"
                className={`button button-small${showFilterBox || activeFilterCount > 0 ? " is-filter-active" : ""}`}
                onClick={() => setShowFilterBox((cur) => !cur)}
              >
                <FunnelIcon size={14} weight="bold" /> {t("Filters")}
                {activeFilterCount > 0 && <span className="filter-count-pill">{activeFilterCount}</span>}
              </button>

              <div className="restore-version-default" role="group" aria-label={t("Version mode")}>
                <span className="restore-toolbar-label">{t("Version mode")}:</span>
                <button
                  type="button"
                  className={`button button-small${defaultVersionMode === "exact" ? " button-primary" : ""}`}
                  onClick={() => setDefaultVersionMode("exact")}
                >
                  {t("Exact imported (default)")}
                </button>
                <button
                  type="button"
                  className={`button button-small${defaultVersionMode === "latest" ? " button-primary" : ""}`}
                  onClick={() => setDefaultVersionMode("latest")}
                >
                  {t("Latest available")}
                </button>
              </div>

              <label className="restore-online-toggle">
                <input
                  type="checkbox"
                  checked={allowOnlineLookup}
                  onChange={(event) => {
                    const next = event.target.checked;
                    setAllowOnlineLookup(next);
                    if (document && targetSystem) {
                      void refreshInstalled(next);
                    }
                  }}
                />
                <GlobeIcon size={14} weight="bold" />
                <span>{t("Online cross-OS lookup")}</span>
              </label>
            </div>

            {showFilterBox && (
              <div className="restore-filter-box">
                <div className="restore-filter-section">
                  <span className="restore-filter-title">{t("Package managers")}</span>
                  <div className="restore-filter-options">
                    {allManagers.map(([mgr, count]) => {
                      const active = managerFilters.has(mgr);
                      return (
                        <label
                          key={mgr}
                          className={`restore-filter-chip${active ? " is-checked" : ""}`}
                        >
                          <input
                            type="checkbox"
                            checked={active}
                            onChange={() => toggleManagerFilter(mgr)}
                          />
                          <span>{mgr}</span>
                          <em>{count}</em>
                        </label>
                      );
                    })}
                  </div>
                </div>

                <div className="restore-filter-section">
                  <span className="restore-filter-title">{t("Status")}</span>
                  <div className="restore-filter-options">
                    {(
                      [
                        ["not-installed", t("Not installed")],
                        ["installed-latest", t("Installed (latest)")],
                        ["update-available", t("Update available")],
                        ["convertible", t("Converted (cross-OS)")],
                        ["unavailable", t("Unavailable")],
                        ["selected", t("Selected only")],
                      ] as [StatusFilter, string][]
                    ).map(([id, label]) => {
                      const active = statusFilters.has(id);
                      return (
                        <label
                          key={id}
                          className={`restore-filter-chip${active ? " is-checked" : ""}`}
                        >
                          <input
                            type="checkbox"
                            checked={active}
                            onChange={() => toggleStatusFilter(id)}
                          />
                          <span>{label}</span>
                        </label>
                      );
                    })}
                  </div>
                </div>

                {activeFilterCount > 0 && (
                  <div className="restore-filter-footer">
                    <span>
                      Showing {filteredItems.length} of {items.length} packages
                    </span>
                    <button
                      type="button"
                      className="button button-small"
                      onClick={clearAllFilters}
                    >
                      {t("Clear filters")}
                    </button>
                  </div>
                )}
              </div>
            )}

            <div className="restore-legend" aria-label="Status color legend">
              <span className="legend-dot is-green">{t("Installed (latest)")}</span>
              <span className="legend-dot is-blue">Installed · {t("Update available")}</span>
              <span className="legend-dot is-orange">
                {t("Unavailable")} / New version available
              </span>
            </div>

            {items.length === 0 ? (
              <div className="empty-state">
                <WarningCircleIcon size={30} weight="bold" />
                <h3>{t("No installable packages found")}</h3>
                <p>The backup may be empty, or its package manager is not available on this system.</p>
              </div>
            ) : grouped.length === 0 ? (
              <div className="empty-state">
                <MagnifyingGlassIcon size={28} weight="bold" />
                <h3>{t("No packages match your current search and filters.")}</h3>
                <button type="button" className="button button-small" onClick={clearAllFilters}>
                  {t("Clear filters")}
                </button>
              </div>
            ) : (
              <div className="restore-groups" ref={groupsRef} data-complete={importDone ? "true" : undefined}>
                {grouped.map(([manager, group]) => {
                  const limit = groupLimits[manager] ?? INITIAL_GROUP_LIMIT;
                  const visibleGroup = group.slice(0, limit);
                  const hiddenCount = Math.max(0, group.length - visibleGroup.length);
                  const isClamped = hiddenCount > 0;
                  return (
                    <div
                      ref={(node) => {
                        groupRefs.current[manager] = node;
                      }}
                      className={`restore-group${doneManagers.has(manager) ? " is-done" : ""}${doneManagers.has(manager) && installDone ? " is-done-glow" : ""}${manager === "unavailable" ? " is-unavailable-group" : ""}`}
                      key={manager}
                    >
                      <div className="restore-group-heading">
                        <span className="manager-name">{manager}</span>
                        <span>
                          {group.filter((item) => selected.has(itemKey(item))).length} selected ·{" "}
                          {group.length} total
                        </span>
                        {doneManagers.has(manager) && <CompleteCheck on={installDone} size={16} />}
                        {installing === manager && (
                          <button
                            className="button button-small"
                            type="button"
                            onClick={() => {
                              if (activeJobId.current)
                                void cancelInstallation(activeJobId.current).catch((error) =>
                                  island.push({
                                    kind: "error",
                                    title: "Could not cancel installation",
                                    message: error instanceof Error ? error.message : String(error),
                                  }),
                                );
                            }}
                          >
                            {t("Cancel installation")}
                          </button>
                        )}
                        {manager !== "unavailable" && manager !== "this app" && !manager.startsWith("aur") && (
                          <button
                            ref={(node) => {
                              installButtons.current[manager] = node;
                            }}
                            className={`button button-small button-primary${doneManagers.has(manager) && installDone ? " is-button-done" : ""}${importDone ? " is-focus-ring" : ""}`}
                            onClick={() => installGroup(manager)}
                            disabled={
                              !isNative ||
                              checkingInstalled ||
                              installing !== null ||
                              !group.some(
                                (item) => isItemSelectable(item) && selected.has(itemKey(item)),
                              )
                            }
                          >
                            <ArrowRightIcon size={13} weight="bold" />
                            {installing === manager
                              ? t("Installing…")
                              : isNative
                                ? `Install with ${manager}`
                                : t("Desktop app required")}
                          </button>
                        )}
                      </div>

                      <div className={`restore-items-wrap${isClamped ? " is-clamped" : ""}`}>
                        <div className="restore-items">
                          {visibleGroup.map((item) => {
                            const key = itemKey(item);
                            const checked = selected.has(key);
                            const selectable = isItemSelectable(item);
                            const visual = itemVisualState(item);
                            const mode = effectiveVersionMode(item);
                            const canChooseVersion =
                              item.supported &&
                              item.installed !== true &&
                              Boolean(item.importedVersion) &&
                              Boolean(item.latestVersion) &&
                              item.importedVersion !== item.latestVersion;

                            return (
                              <div
                                className={`restore-item is-state-${visual}${!item.supported ? " is-unsupported" : ""}${item.installed === true ? " is-installed" : ""}${checked ? " is-selected" : ""}`}
                                key={key}
                                data-list-item
                              >
                                <label className="restore-item-check-area">
                                  <input
                                    type="checkbox"
                                    checked={checked}
                                    disabled={!selectable || installing !== null || checkingInstalled}
                                    onChange={() => toggle(item)}
                                  />
                                  <span className="custom-check">
                                    {checked && <CheckIcon size={12} weight="bold" />}
                                  </span>
                                  <span className="restore-item-main">
                                    <span className="restore-package-name" title={item.targetName !== item.originalName ? `${item.originalName} → ${item.targetName}` : item.targetName}>
                                      {item.targetName !== item.originalName ? (
                                        <>
                                          <span className="restore-pkg-orig">{item.originalName}</span>
                                          <ArrowRightIcon size={11} weight="bold" />
                                          <strong className="restore-pkg-target">{item.targetName}</strong>
                                        </>
                                      ) : (
                                        <strong className="restore-pkg-target">{item.targetName}</strong>
                                      )}
                                    </span>

                                    <span className="restore-version-meta">
                                      {item.importedVersion && (
                                        <span className="ver-pill">
                                          Imported: <code>{item.importedVersion}</code>
                                        </span>
                                      )}
                                      {item.installedVersion && (
                                        <span className="ver-pill">
                                          Installed: <code>{item.installedVersion}</code>
                                        </span>
                                      )}
                                      {item.latestVersion && (
                                        <span
                                          className={`ver-pill${item.updateAvailable ? " is-ver-new" : ""}`}
                                        >
                                          Latest: <code>{item.latestVersion}</code>
                                        </span>
                                      )}
                                      {item.exclusiveOs && (
                                        <span className="ver-pill is-ver-exclusive">
                                          {item.exclusiveOs === "Driver"
                                            ? "Driver · skipped for safety"
                                            : item.exclusiveOs === "Discontinued"
                                              ? "Discontinued"
                                              : item.exclusiveOs === "This app"
                                                ? "This app"
                                                : `${item.exclusiveOs}-only`}
                                        </span>
                                      )}
                                    </span>

                                    {!item.exclusiveOs && (
                                      <span
                                        className="restore-warning"
                                        title={
                                          item.warning ??
                                          "Name retained; the package manager checks availability at install."
                                        }
                                      >
                                        {item.warning ??
                                          "Name retained; the package manager checks availability at install."}
                                      </span>
                                    )}

                                    <span
                                      className={`restore-install-status is-status-${visual}`}
                                    >
                                      {item.exclusiveOs === "This app"
                                        ? "✓ Already running (DistroMigrator)"
                                        : visual === "installed-latest"
                                        ? "✓ Already installed (latest version)"
                                        : visual === "installed-updatable"
                                          ? `↑ Installed (${item.installedVersion || item.importedVersion || "exact"}) — update to ${item.latestVersion} available`
                                          : visual === "new-updatable"
                                            ? `● Not installed — newer version ${item.latestVersion} available`
                                            : visual === "aur"
                                              ? `◆ Available in AUR (${item.targetName}) — install yay or paru`
                                              : visual === "unavailable"
                                                ? item.exclusiveOs === "Driver"
                                                  ? "✕ Skipped — hardware driver (manage via target OS)"
                                                  : item.exclusiveOs === "Discontinued"
                                                    ? "✕ Unavailable (discontinued software)"
                                                    : item.exclusiveOs
                                                      ? `✕ Unavailable (${item.exclusiveOs}-exclusive)`
                                                      : "✕ Unavailable on this OS"
                                                : item.installed === false
                                                  ? "Not installed — ready to install"
                                                  : "Ready to install"}
                                    </span>
                                  </span>
                                </label>

                                {canChooseVersion && (
                                  <div className="restore-item-version-switch">
                                    <button
                                      type="button"
                                      className={mode === "exact" ? "is-active" : ""}
                                      onClick={() =>
                                        setVersionPrefs((cur) => ({ ...cur, [key]: "exact" }))
                                      }
                                    >
                                      {t("Exact")}
                                    </button>
                                    <button
                                      type="button"
                                      className={mode === "latest" ? "is-active" : ""}
                                      onClick={() =>
                                        setVersionPrefs((cur) => ({ ...cur, [key]: "latest" }))
                                      }
                                    >
                                      {t("Latest")}
                                    </button>
                                  </div>
                                )}
                              </div>
                            );
                          })}
                        </div>
                        {isClamped && <div className="restore-items-fade" aria-hidden="true" />}
                      </div>

                      {(isClamped || group.length > INITIAL_GROUP_LIMIT) && (
                        <div className="restore-group-pagination">
                          {isClamped && (
                            <>
                              <button
                                type="button"
                                className="button button-small"
                                onClick={() =>
                                  setGroupLimits((cur) => ({
                                    ...cur,
                                    [manager]: (cur[manager] ?? INITIAL_GROUP_LIMIT) + SHOW_MORE_STEP,
                                  }))
                                }
                              >
                                {t("Show more")} (+{Math.min(SHOW_MORE_STEP, hiddenCount)})
                              </button>
                              <button
                                type="button"
                                className="button button-small"
                                onClick={() =>
                                  setGroupLimits((cur) => ({
                                    ...cur,
                                    [manager]: group.length,
                                  }))
                                }
                              >
                                {t("Show all")} ({group.length})
                              </button>
                            </>
                          )}
                          {!isClamped && group.length > INITIAL_GROUP_LIMIT && (
                            <button
                              type="button"
                              className="button button-small"
                              onClick={() =>
                                setGroupLimits((cur) => ({
                                  ...cur,
                                  [manager]: INITIAL_GROUP_LIMIT,
                                }))
                              }
                            >
                              {t("Collapse")}
                            </button>
                          )}
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            )}

            <div className="restore-hint">
              <Person hat="beanie" pose="wave" size={34} />
              <Bubble>{t("Check every mapping before you install")}</Bubble>
            </div>
          </LiquidPanel>
        </>
      )}
    </div>
  );
}
