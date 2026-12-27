import { MigrationScene } from "./MigrationScene";
import { useMotion } from "../motion/MotionProvider";

export function SplashScreen({ leaving }: { leaving: boolean }) {
  const motion = useMotion();

  return (
    <div className={`splash-screen splash-modern ${leaving ? "is-leaving" : ""}`} role="status" aria-label="Starting DistroMigrator" data-amb="section">
      <div className="splash-modern-glow" aria-hidden="true" />
      <div className="splash-modern-content">
        <MigrationScene variant="splash" animate={motion.active} className="splash-migration-art" />
        <div className="splash-modern-copy">
          <span>YOUR SETUP, READY TO MOVE</span>
          <h1>Distro<span className="brand-accent">Migrator</span></h1>
          <p>Preparing your workspace</p>
        </div>
        <div className="splash-modern-progress" aria-hidden="true"><span /></div>
      </div>
    </div>
  );
}
