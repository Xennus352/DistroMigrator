import { useEffect, useRef, useState } from "react";
import { ArrowRightIcon, CheckCircleIcon, ShieldCheckIcon } from "@phosphor-icons/react";
import type { SystemInfo } from "../../types";

const completionKey = "distromigrator-onboarding-v1";

export function needsOnboarding() {
  try { return localStorage.getItem(completionKey) !== "complete"; }
  catch { return true; }
}

export function Onboarding({ system, onComplete }: { system: SystemInfo | null; onComplete: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [step, setStep] = useState(0);
  const detected = system?.distro?.name ?? system?.os ?? "your operating system";
  const available = system?.packageManagers.filter((manager) => manager.available) ?? [];

  useEffect(() => {
    const element = dialog.current;
    if (!element) return;
    if (!element.open) element.showModal();
    return () => { if (element.open) element.close(); };
  }, []);

  const finish = () => {
    try { localStorage.setItem(completionKey, "complete"); } catch { /* The guide remains dismissible for this session. */ }
    onComplete();
  };

  return (
    <dialog className="welcome-dialog" ref={dialog} aria-labelledby="welcome-title" onCancel={(event) => { event.preventDefault(); finish(); }}>
      <div className="welcome-shell" data-step={step}>
        <div className="welcome-brand">
          <img src="/brand/logo-v2-96.png" alt="" width="42" height="42" />
          <span>DistroMigrator <small>first run</small></span>
          <button className="welcome-skip" onClick={finish}>Skip guide</button>
        </div>

        <div className="welcome-story" key={step}>
          {step === 0 ? <>
            <span className="section-kicker">A portable setup, thoughtfully packed</span>
            <h2 id="welcome-title">Your next system can feel like home.</h2>
            <p>Build a readable inventory of software and selected settings, then review what can move before anything is installed.</p>
            <div className="welcome-scene" aria-hidden="true"><span className="welcome-node welcome-node-source">this setup</span><i /><span className="welcome-node welcome-node-file">backup</span><i /><span className="welcome-node welcome-node-destination">next system</span></div>
            <ul className="welcome-points"><li><CheckCircleIcon size={17} weight="fill" /> Scans only read your system</li><li><CheckCircleIcon size={17} weight="fill" /> Every package is reviewed before install</li></ul>
          </> : <>
            <span className="section-kicker">Compatibility overview</span>
            <h2 id="welcome-title">A clear view of what can move.</h2>
            <p>DistroMigrator detects the local operating system and available package managers. Availability is not a promise that every package exists on another system.</p>
            <div className="welcome-detected">
              <span className="welcome-detected-mark"><ShieldCheckIcon size={20} weight="bold" /></span>
              <div><small>Detected system</small><strong>{detected}</strong><span>{system?.architecture ?? "Checking architecture…"}</span></div>
              <b>{available.length} manager{available.length === 1 ? "" : "s"}</b>
            </div>
            <div className="welcome-manager-list" aria-label="Available package managers">
              {available.length ? available.map((manager) => <span key={manager.id}>{manager.name}</span>) : <span>Detection is still running. You can rescan from the workspace.</span>}
            </div>
            <p className="welcome-note">Backups are Markdown files you choose where to save. Configuration files are never applied automatically.</p>
          </>}
        </div>

        <div className="welcome-footer">
          <div className="welcome-progress" aria-label={`Step ${step + 1} of 2`}><i className={step === 0 ? "is-current" : "is-done"} /><i className={step === 1 ? "is-current" : ""} /></div>
          {step === 0 ? <button className="button button-primary" onClick={() => setStep(1)}>See compatibility <ArrowRightIcon size={16} weight="bold" /></button> : <button className="button button-primary" onClick={finish}>Open workspace <ArrowRightIcon size={16} weight="bold" /></button>}
        </div>
      </div>
    </dialog>
  );
}
