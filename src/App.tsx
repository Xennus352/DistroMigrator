import { useCallback, useEffect, useLayoutEffect, useRef, useState, type CSSProperties, type MouseEvent } from "react";
import { ArrowsClockwiseIcon, ExportIcon, GearSixIcon, HouseIcon, LinuxLogoIcon, MoonIcon, PackageIcon, SunIcon, TerminalWindowIcon, TranslateIcon, WindowsLogoIcon } from "@phosphor-icons/react";
import "@fontsource-variable/inter";
import "@fontsource/jetbrains-mono/400.css";
import "@fontsource/jetbrains-mono/600.css";
import "./App.css";
import "./styles/motion.css";
import "./styles/nav.css";
import "./styles/layout.css";
import "./styles/minimal.css";
import "./styles/transition.css";
import "./styles/mascots.css";
import "./styles/studio.css";
import { detectSystem, getAppBuildInfo, isNative, listBackupHistory, scanSystem } from "./lib/tauri";
import { invoke } from "@tauri-apps/api/core";
import type { BackupHistoryEntry, ScanResult, SystemInfo } from "./types";
import { DynamicIsland } from "./components/DynamicIsland";
import { UpdateModal } from "./components/UpdateModal";
import { useDynamicIsland } from "./features/dynamic-island/DynamicIslandContext";
import { useMotion } from "./motion/MotionProvider";
import { useI18n } from "./i18n/I18nContext";

import { useRequirements } from "./hooks/useRequirements";
import { usePanelRealtime } from "./hooks/usePanelRealtime";
import { compareSemver } from "./lib/panel";
import { resolveDistroLogo } from "./features/os-detector/OsHero";
import { Overview, type AppView } from "./features/dashboard/Overview";
import { ScannerView } from "./features/scanner-exporter/ScannerView";
import { RestoreView } from "./features/markdown-importer/RestoreView";
import { SettingsView } from "./features/settings/SettingsView";
import { AppVersionsView } from "./features/versions/AppVersionsView";
import { LiquidPanel } from "./features/liquid-edges/LiquidPanel";
import { useUpdater } from "./hooks/useUpdater";
import { needsOnboarding, Onboarding } from "./features/onboarding/Onboarding";
import "./features/onboarding/onboarding.css";

const navigation = [
  { id: "overview" as const, label: "Overview", icon: HouseIcon },
  { id: "scan" as const, label: "Create backup", icon: ExportIcon },
  { id: "restore" as const, label: "Restore setup", icon: TerminalWindowIcon },
  { id: "versions" as const, label: "App versions", icon: PackageIcon },
  { id: "settings" as const, label: "Settings", icon: GearSixIcon },
];

type Veil = { key: number; color: string };

function App() {
  const motion = useMotion();
  const { locale, toggleLocale, t } = useI18n();
  const [appVersion, setAppVersion] = useState("0.3.0");

  const [theme, setTheme] = useState<"light" | "dark">(() => {
    return document.documentElement.dataset.theme === "dark" ? "dark" : "light";
  });
  const island = useDynamicIsland();
  const [view, setView] = useState<AppView>("overview");
  const [showOnboarding, setShowOnboarding] = useState(needsOnboarding);
  const [system, setSystem] = useState<SystemInfo | null>(null);
  const [scan, setScan] = useState<ScanResult | null>(null);
  const [backupHistory, setBackupHistory] = useState<BackupHistoryEntry[]>([]);
  const [detecting, setDetecting] = useState(true);
  const [scanning, setScanning] = useState(false);
  const [veil, setVeil] = useState<Veil | null>(null);
  const switching = useRef(false);
  const frameRef = useRef<HTMLDivElement>(null);
  const onUpdateAvailable = useCallback((version: string) => {
    island.push({ kind: "info", title: `Version ${version} available`, message: "Open App versions to download the update." });
  }, [island]);
  const updater = useUpdater(onUpdateAvailable);
  const onLiveRelease = useCallback((version: string) => {
    island.push({
      kind: "info",
      title: `New release v${version} published`,
      message: "Checking signed auto-updater automatically…",
    });
    void updater.check(true);
  }, [island, updater]);
  const panel = usePanelRealtime(onLiveRelease);
  const currentVersion = updater.version !== "Preview" ? updater.version : appVersion;
  const appControl = panel.info?.appControl ?? null;
  const belowMinVersion = Boolean(
    appControl?.forceUpdate &&
    appControl.minSupportedVersion &&
    compareSemver(currentVersion, appControl.minSupportedVersion) < 0
  );
  const requirements = useRequirements((event) => {
    island.push({
      kind: event.kind,
      title: "Requirements",
      message: event.message,
      dismissible: true,
    });
  });
  const initialDetection = useRef(false);

  useLayoutEffect(() => {
    document.documentElement.dataset.theme = theme;
    document.documentElement.style.colorScheme = theme;
    try { localStorage.setItem("distromigrator-theme", theme); } catch (_) { /* Keep the selected theme for this session. */ }
    if (isNative && /Mac/i.test(navigator.platform)) {
      document.documentElement.dataset.nativeGlass = "true";
      void invoke("set_glass_theme", { dark: theme === "dark" }).catch(() => {});
    }
  }, [theme]);

  const toggleTheme = (event: MouseEvent<HTMLButtonElement>) => {
    if (switching.current) return;
    const next = theme === "light" ? "dark" : "light";
    const rect = event.currentTarget.getBoundingClientRect();
    document.documentElement.style.setProperty("--veil-x", `${rect.left + rect.width / 2}px`);
    document.documentElement.style.setProperty("--veil-y", `${rect.top + rect.height / 2}px`);
    const reduced = !motion.active;
    if (reduced) {
      setTheme(next);
      return;
    }
    switching.current = true;
    document.documentElement.dataset.themeSwitching = "true";
    setVeil({ key: Date.now(), color: next === "dark" ? "#10151c" : "#f7f8fa" });
    window.setTimeout(() => setTheme(next), 180);
    window.setTimeout(() => {
      setVeil(null);
      delete document.documentElement.dataset.themeSwitching;
      switching.current = false;
    }, 440);
  };

  const runDetection = useCallback(async (manual = false) => {
    setDetecting(true);
    const id = island.push({
      id: "system-detection",
      silent: !manual,
      kind: "progress",
      title: manual ? "Rescanning system" : "Detecting system",
      message: "Checking OS, distribution, and package managers…",
      progress: 0.22,
      progressLabel: "22%",
    });
    try {
      const detected = await detectSystem();
      setSystem(detected);
      const platform = detected.distro?.name ?? detected.os;
      island.update(id, {
        kind: "success",
        title: manual ? "System refreshed" : "System detected",
        message: `${platform} · ${detected.packageManagers.filter((m) => m.available).length} managers · ${detected.tools.length} tools`,
        progress: 1,
        progressLabel: "100%",
      });
    } catch (error) {
      island.update(id, {
        kind: "error",
        title: "Detection failed",
        message: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setDetecting(false);
    }
  }, [island]);

  useEffect(() => {
    if (initialDetection.current) return;
    initialDetection.current = true;
    runDetection();
    void getAppBuildInfo().then((info) => setAppVersion(info.version)).catch(() => {});
    void listBackupHistory().then(setBackupHistory).catch((error) => {
      island.push({ kind: "error", title: "Backup history unavailable", message: error instanceof Error ? error.message : String(error) });
    });
  }, [runDetection, island]);

  const handleScan = useCallback(async (paths: string[]) => {
    setScanning(true);
    try {
      const result = await scanSystem(paths);
      setScan(result);
      setSystem(result.system);
      return result;
    } finally {
      setScanning(false);
    }
  }, []);

  const goTo = (next: AppView) => {
    if (next === view) return;
    setView(next);
  };

  const current = navigation.find((item) => item.id === view) ?? navigation[0];
  const availableManagers = system?.packageManagers.filter((manager) => manager.available).length ?? 0;
  const hostName = system?.distro?.name ?? system?.os ?? "Local machine";
  const hostLogo = resolveDistroLogo(system?.distro);
  const veilStyle = veil
    ? ({ background: veil.color } as CSSProperties)
    : undefined;

  return (
    <div className="app-root" data-phase={detecting ? "busy" : system ? "done" : "idle"}>
      {veil && <div key={veil.key} className="theme-veil" aria-hidden="true" style={veilStyle} />}
      <DynamicIsland />
      <UpdateModal updater={updater} currentVersion={currentVersion} />
      {showOnboarding && <Onboarding system={system} onComplete={() => setShowOnboarding(false)} />}

      <div className="app-layout">
        <aside className="app-sidebar-wrap">
          <div className="app-sidebar" data-amb="section">
            <div className="brand-block">
              <img src="/brand/logo-v2-256.png" alt="DistroMigrator" width={44} height={44} decoding="async" className="brand-logo" data-amb="breathe" />
              <div className="brand-copy">
                <strong className="brand-wordmark">Distro<span>Migrator</span></strong>
                <span className="brand-sub">{t("portable setup studio")}</span>
                <span className="brand-version">v{updater.version !== "Preview" ? updater.version : appVersion}</span>
              </div>
            </div>

            <span className="sidebar-label">{t("Workspace")}</span>
            <nav className="sidebar-nav" aria-label="Primary navigation">
              {navigation.map((item) => {
                const Icon = item.icon;
                const translatedLabel = t(item.label);
                return (
                  <button
                    key={item.id}
                    className={view === item.id ? "is-active" : ""}
                    title={translatedLabel}
                    aria-current={view === item.id ? "page" : undefined}
                    onClick={() => goTo(item.id)}
                    data-magnet="nav"
                  >
                    <span className="nav-icon"><Icon size={18} weight="bold" /></span>
                    <span>{translatedLabel}</span>
                    {item.id === "versions" && (updater.status === "available" || updater.status === "ready") && (
                      <span className="nav-update-dot" aria-label="Update available" />
                    )}
                  </button>
                );
              })}
            </nav>

            <div className="sidebar-system-card" title={hostName} aria-label={`Host machine: ${hostName}`} data-magnet="host" data-amb="drift">
              <span className="sidebar-host-copy">
                <strong>{hostName}</strong>
                <small>{system?.architecture ?? "detecting"}</small>
              </span>
              {hostLogo ? <img src={hostLogo} alt="" className="sidebar-host-logo" /> : system?.os === "Windows" ? (
                <WindowsLogoIcon size={17} weight="bold" className="sidebar-host-logo" />
              ) : (
                <LinuxLogoIcon size={17} weight="bold" className="sidebar-host-logo" />
              )}
            </div>

            <p className="sidebar-footnote">{t("scans never change your system")}</p>
          </div>
        </aside>

        <main className="app-main">
          <header className="app-topbar" data-amb="section">
            {view === "overview" ? (
              <div className="topbar-title is-quiet is-empty" aria-hidden="true" />
            ) : (
              <div className="topbar-title is-quiet">
                <strong>{t(current.label)}</strong>
              </div>
            )}
            <div className="topbar-actions">
              <button
                className={`translate-switch${locale === "my" ? " is-active" : ""}`}
                onClick={toggleLocale}
                aria-label={locale === "en" ? t("Switch to Myanmar") : t("Undo to English")}
                title={locale === "en" ? t("Switch to Myanmar") : t("Undo to English")}
              >
                <TranslateIcon size={16} weight="bold" />
                <span>{locale === "en" ? "MY" : "EN ↺"}</span>
              </button>
              <button className="theme-switch" onClick={toggleTheme} aria-label={`Switch to ${theme === "light" ? "dark" : "light"} mode`} title={`Switch to ${theme === "light" ? "dark" : "light"} mode`} data-magnet="theme">
                {theme === "light" ? <MoonIcon size={16} weight="bold" /> : <SunIcon size={16} weight="bold" />}
                <span>{theme === "light" ? t("dark") : t("light")}</span>
              </button>
              <button className="icon-button" onClick={() => runDetection(true)} disabled={detecting} aria-label={t("Rescan system")} data-magnet="rescan">
                <ArrowsClockwiseIcon size={17} weight="bold" className={detecting ? "is-spinning" : ""} />
              </button>
            </div>
          </header>

          <LiquidPanel className="app-content-shell" accent="cyan" pressable={false} tilt={false}>
            <div className="app-content-scroll">
              <div className="view-frame" key={view} ref={frameRef}>
                {appControl?.maintenanceMode && (
                  <div className="panel-live-banner is-warn" role="status" style={{ marginBottom: 14, padding: "12px 16px", borderRadius: 14, border: "1px solid rgba(245, 158, 11, 0.45)", background: "rgba(245, 158, 11, 0.12)" }}>
                    <strong>{t("Maintenance notice")}</strong>
                    <p style={{ margin: "4px 0 0", fontSize: "0.875rem" }}>{appControl.maintenanceMessage}</p>
                  </div>
                )}
                {belowMinVersion && (
                  <div className="panel-live-banner is-warn" role="alert" style={{ marginBottom: 14, padding: "12px 16px", borderRadius: 14, border: "1px solid rgba(239, 68, 68, 0.45)", background: "rgba(239, 68, 68, 0.1)", display: "flex", alignItems: "center", justifyContent: "space-between", gap: 12, flexWrap: "wrap" }}>
                    <div>
                      <strong>{t("Update required")} (v{appControl?.minSupportedVersion}+)</strong>
                      <p style={{ margin: "4px 0 0", fontSize: "0.875rem" }}>Your current version v{currentVersion} is below the minimum supported version.</p>
                    </div>
                    <button className="button button-primary" onClick={() => { goTo("versions"); void updater.check(); }}>{t("Update now")}</button>
                  </div>
                )}
                {appControl?.announcementTitle && (
                  <div className="panel-live-banner" role="status" style={{ marginBottom: 14, padding: "12px 16px", borderRadius: 14, border: "1px solid rgba(56, 189, 248, 0.35)", background: "rgba(56, 189, 248, 0.1)" }}>
                    <strong>{appControl.announcementTitle}</strong>
                    {appControl.announcementBody && <p style={{ margin: "4px 0 0", fontSize: "0.875rem" }}>{appControl.announcementBody}</p>}
                  </div>
                )}
                {view === "overview" && (
                  <>
                    <Overview system={system} scan={scan} history={backupHistory} onNavigate={goTo} />
                  </>
                )}
                {view === "scan" && (
                  <ScannerView scan={scan} scanning={scanning} onScan={handleScan} onHistoryUpdate={setBackupHistory} />
                )}
                {view === "restore" && <RestoreView targetSystem={system} />}
                {view === "versions" && (
                  <AppVersionsView system={system} updater={updater} requirements={requirements} panel={panel} />
                )}
                {view === "settings" && (
                  <SettingsView system={system} onRescan={() => runDetection(true)} updater={updater} requirements={requirements} activities={island.activities} />
                )}
              </div>
            </div>
          </LiquidPanel>

          <footer className="app-statusbar" data-amb="section">
            <span className="statusbar-item"><i className={`statusbar-dot ${detecting ? "is-busy" : ""}`} data-amb="pulse" />{detecting ? t("scanning host") : t("system ready")}</span>
            <span className="statusbar-item statusbar-mono">{availableManagers} managers · {system?.tools.length ?? 0} tools</span>
            <span className="statusbar-item statusbar-mono">{panel.connected ? "panel live" : "panel offline"}</span>
            <span className="statusbar-item statusbar-right statusbar-mono">{t("scan is read-only")}</span>
          </footer>
        </main>
      </div>
    </div>
  );
}

export default App;
