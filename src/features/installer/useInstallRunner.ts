import { useCallback } from "react";
import { installPackages, listenInstallProgress } from "../../lib/tauri";
import type { PackageInstallSpec } from "../../types";
import { useDynamicIsland } from "../dynamic-island/DynamicIslandContext";

export function useInstallRunner() {
  const island = useDynamicIsland();

  return useCallback(
    async (manager: string, packages: string[], jobId: string, packageSpecs?: PackageInstallSpec[]) => {
      if (!packages.length) {
        throw new Error("Select at least one package to install.");
      }

      const unlisten = await listenInstallProgress((progress) => {
        if (progress.jobId !== jobId) return;
        const ratio = progress.total ? progress.completed / progress.total : 0;
        island.update(jobId, {
          kind: progress.state === "failed" ? "error" : "progress",
          title:
            progress.state === "failed"
              ? "Installation stopped"
              : progress.state === "succeeded"
                ? "Installation complete"
                : `Installing with ${manager}`,
          message: progress.message || progress.package,
          detail: progress.package,
          progress: ratio,
          progressLabel: `${progress.completed}/${progress.total}`,
        });
      });

      const id = island.push({
        id: jobId,
        kind: "progress",
        title: `Installing with ${manager}`,
        message: `Preparing ${packages.length} package${packages.length === 1 ? "" : "s"}…`,
        detail: packages.join(", "),
        progress: 0,
        progressLabel: `0/${packages.length}`,
      });

      try {
        const summary = await installPackages({ jobId, manager, packages, packageSpecs });
        island.update(id, {
          kind: summary.succeeded ? "success" : "error",
          title: summary.succeeded ? "Installation verified" : summary.status === "partial" ? "Partially restored" : summary.status === "cancelled" ? "Installation cancelled" : "Installation stopped",
          message: summary.status === "partial" ? `${summary.verifiedPackages.length}/${packages.length} verified. ${summary.message}` : summary.message,
          progress: summary.succeeded ? 1 : undefined,
          progressLabel: summary.succeeded ? `${packages.length}/${packages.length}` : undefined,
        });
        return summary;
      } catch (error) {
        island.update(id, {
          kind: "error",
          title: "Installation failed",
          message: error instanceof Error ? error.message : String(error),
        });
        throw error;
      } finally {
        unlisten();
      }
    },
    [island],
  );
}
