import { MigrationScene } from "../../components/MigrationScene";

/** Overview figure: source machine → Markdown sheet → target machine. */
export function MigrationFlowFigure({
  className = "",
  idle = false,
  phase,
}: {
  className?: string;
  idle?: boolean;
  phase?: "idle" | "busy" | "done" | "error";
}) {
  void idle;
  void phase;
  return <MigrationScene variant="home" className={className} />;
}
