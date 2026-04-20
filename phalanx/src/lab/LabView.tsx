/**
 * Plan 01-04 — Lab view top-level layout.
 *
 * Task 1 ships:
 *   - Toolbar with the page title + ingest status / error surface
 *   - DropZone (always visible — empty-state pitch when no reports;
 *     compact secondary affordance when reports exist)
 *   - Leaderboard placeholder div (real Leaderboard lands in Task 2)
 *   - ProgressIndicator pinned bottom-right
 *
 * Task 2 replaces the leaderboard placeholder with the real
 * `<Leaderboard />` + `<ReportDetail />` wiring (selectedId state +
 * useReportDetail hook + ModellingQualityBadge).
 */
import { commands } from "@/ipc/bindings";
import { useQuery } from "@tanstack/react-query";
import { useCallback } from "react";
import { DropZone } from "./DropZone";
import { ProgressIndicator } from "./ProgressIndicator";
import { useImportedReports } from "./useImportedReports";
import { useIngestReport } from "./useIngestReport";
import { classifyIngestError } from "./types";

const DEFAULT_FLOOR = 90;

export function LabView() {
  const reports = useImportedReports();
  const floorQ = useQuery<number, Error>({
    queryKey: ["mq-floor"],
    queryFn: async () => {
      const res = await commands.getModellingQualityFloor();
      if (res.status === "error") throw new Error(String(res.error));
      return res.data;
    },
    staleTime: Number.POSITIVE_INFINITY,
  });
  const ingest = useIngestReport();

  const handleIngest = useCallback((path: string) => ingest.mutate(path), [ingest]);

  const _floor = floorQ.data ?? DEFAULT_FLOOR;
  const rows = reports.data ?? [];
  const hasRows = rows.length > 0;
  const ingestError = ingest.error ? classifyIngestError(ingest.error.message) : null;
  const ingestStatus = ingest.isPending
    ? "Ingesting..."
    : ingest.data && ingest.data.outcome === "already_imported"
      ? "Already imported."
      : null;

  return (
    <div className="phalanx-lab-view" data-testid="lab-view">
      <div className="phalanx-toolbar" data-testid="lab-toolbar">
        <span className="phalanx-toolbar__title">Lab</span>
        <div className="flex items-center gap-3">
          {ingestStatus && (
            <span className="text-neutral-400 text-xs" data-testid="lab-ingest-status">
              {ingestStatus}
            </span>
          )}
          {ingestError && (
            <span className="text-red-400 text-xs" data-testid="lab-ingest-error">
              {ingestError}
            </span>
          )}
        </div>
      </div>

      {hasRows ? (
        <DropZone onIngestStart={handleIngest} compact />
      ) : (
        <DropZone onIngestStart={handleIngest} />
      )}

      {/* Task 2 replaces this with the real Leaderboard + ReportDetail. */}
      <div data-testid="leaderboard-pending" className="phalanx-leaderboard__empty">
        {hasRows
          ? `${rows.length} report${rows.length === 1 ? "" : "s"} imported (Task 2 wiring pending).`
          : "No reports imported yet \u2014 drop a Strategy Tester .htm to start."}
      </div>

      <ProgressIndicator />
    </div>
  );
}

export default LabView;
