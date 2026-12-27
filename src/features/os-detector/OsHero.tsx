import {
  ArrowsClockwiseIcon,
  CheckCircleIcon,
  CommandIcon,
  HardDrivesIcon,
  LinuxLogoIcon,
  TerminalWindowIcon,
  UserCircleIcon,
  WindowsLogoIcon,
} from "@phosphor-icons/react";
import type { SystemInfo } from "../../types";
import type { SystemDetails } from "../../hooks/useSystemInfo";
import { LiquidPanel } from "../liquid-edges/LiquidPanel";
import { Person } from "../../figures/Figure";
import { CompleteCheck, CountUp, useKeyedOneShot } from "../../motion/useCompletion";

export function resolveDistroLogo(distro: SystemInfo["distro"] | undefined): string | null {
  if (!distro) return null;
  const haystack = `${distro.id} ${distro.name} ${distro.variant}`.toLowerCase();
  if (haystack.includes("arch")) return "/arch-logo.svg";
  if (haystack.includes("ubuntu")) return "/ubuntu-logo.svg";
  if (haystack.includes("kali")) return "/kali-logo.svg";
  if (haystack.includes("parrot")) return "/parrot-logo.svg";
  if (haystack.includes("debian")) return "/debian-logo.svg";
  if (haystack.includes("fedora")) return "/fedora-logo.svg";
  return null;
}

/** Reduce a version banner to a bare number, e.g. "bash 5.3.20" -> "5.3.20". */
function shortVersion(value: string | undefined | null): string {
  if (!value) return "";
  const match = value.match(/(\d+(?:\.\d+)+)/);
  return match ? match[1] : value.trim();
}

export function OsHero({
  system,
  loading,
  onRescan,
  systemDetails,
}: {
  system: SystemInfo | null;
  loading: boolean;
  onRescan: () => void;
  systemDetails: SystemDetails | null;
}) {
  const distro = system?.distro;
  const availableManagers = system?.packageManagers.filter((manager) => manager.available) ?? [];
  const distroLogo = resolveDistroLogo(distro);
  const PlatformIcon = system?.os === "Windows" ? WindowsLogoIcon : LinuxLogoIcon;

  const platformName = distro?.name ?? system?.os ?? "Reading your system";
  const platformMeta = system
    ? [distro?.version, distro?.codename, system.architecture].filter(Boolean).join("  ·  ")
    : "Inspecting package managers and toolchains…";
  const memoryPercent = systemDetails?.memoryPercent ?? 0;
  const done = useKeyedOneShot(
    system ? `${system.os}:${system.tools.length}:${system.packageManagers.length}` : null,
  );
  const phase = loading ? "busy" : system ? "done" : "idle";

  return (
    <LiquidPanel className="system-hero" accent="cyan" elevated>
      <div className="system-hero-topline">
        <span className="section-kicker">Detected platform</span>
        <div className="system-hero-topline-actions">
          <span className="system-live-badge">
            <span className="system-live-dot" />
            {loading ? "scanning" : "live"}
            {system && <CompleteCheck on={done} size={14} />}
          </span>
          <button className="icon-button" onClick={onRescan} disabled={loading} aria-label="Rescan system">
            <ArrowsClockwiseIcon size={16} weight="bold" className={loading ? "is-spinning" : ""} />
          </button>
        </div>
      </div>

      <div className="system-hero-headline">
        <div className="system-hero-figure" data-amb="breathe">
          <Person hat="cap" accessory="crate" pose="lift" size={62} />
        </div>

        <div className="system-hero-identity">
          <div className="system-emblem" data-amb="sway">
            {distroLogo ? (
              <img src={distroLogo} alt={`${platformName} logo`} className="emblem-logo" />
            ) : (
              <span className="emblem-core"><PlatformIcon size={26} weight="bold" /></span>
            )}
          </div>
          <div>
            <h1>{platformName}</h1>
            <p>{platformMeta}</p>
            <div className="manager-row" data-amb="slide">
              {availableManagers.length === 0 && (
                <span className="muted-copy">No supported package manager was found.</span>
              )}
              {availableManagers.map((manager) => (
                <span className="manager-chip" key={manager.id}>
                  <span className="manager-dot" />
                  {manager.name}
                </span>
              ))}
            </div>
          </div>
        </div>
      </div>

      {systemDetails && (
        <div className="system-stat-strip" data-amb="group" data-phase={phase}>
          <div className="system-stat">
            <span className="system-stat-icon"><CommandIcon size={14} weight="bold" /></span>
            <span className="system-stat-body">
              <span className="system-stat-label">Architecture</span>
              <span className="system-stat-value">{systemDetails.arch}</span>
            </span>
          </div>

          <div className="system-stat">
            <span className="system-stat-icon"><HardDrivesIcon size={14} weight="bold" /></span>
            <span className="system-stat-body">
              <span className="system-stat-label">Memory</span>
              <span className="system-stat-value">{systemDetails.memoryUsed} <em>/ {systemDetails.memoryTotal}</em></span>
              <span className="system-stat-meter" aria-hidden="true">
                <span style={{ width: `${Math.min(100, Math.max(3, memoryPercent))}%` }} />
              </span>
            </span>
          </div>

          <div className="system-stat">
            <span className="system-stat-icon"><TerminalWindowIcon size={14} weight="bold" /></span>
            <span className="system-stat-body">
              <span className="system-stat-label">Shell</span>
              <span className="system-stat-value">{systemDetails.shell} <em>{shortVersion(systemDetails.shellVersion)}</em></span>
            </span>
          </div>

          <div className="system-stat">
            <span className="system-stat-icon"><UserCircleIcon size={14} weight="bold" /></span>
            <span className="system-stat-body">
              <span className="system-stat-label">Host</span>
              <span className="system-stat-value">{systemDetails.username}<em>@{systemDetails.hostname}</em></span>
            </span>
          </div>
        </div>
      )}

      <div className="system-proof-row">
        <div className="system-proof">
          <CheckCircleIcon size={15} weight="bold" />
          <span><strong><CountUp value={availableManagers.length} play={!!system} /></strong> package managers</span>
        </div>
        <div className="system-proof">
          <CheckCircleIcon size={15} weight="bold" />
          <span><strong><CountUp value={system?.tools.length ?? 0} play={!!system} /></strong> toolchains</span>
        </div>
        <div className="system-proof">
          <CheckCircleIcon size={15} weight="bold" />
          <span>read-only scan</span>
        </div>
      </div>
    </LiquidPanel>
  );
}
