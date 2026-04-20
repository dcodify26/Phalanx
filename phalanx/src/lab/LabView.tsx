/**
 * Plan 01-04 — Lab view top-level layout (Task 2 wiring).
 *
 * - Toolbar with the page title + ingest status / error surface
 * - DropZone (always visible — full empty-state when no rows;
 *   compact secondary affordance when rows exist)
 * - Leaderboard with click-to-select
 * - ReportDetail rendered when a row is selected and detail is loaded
 * - ProgressIndicator pinned bottom-right
 *
 * Auto-selects the just-imported row on a successful ingest mutation
 * so the user lands in the detail view immediately.
 */
import { commands } from "@/ipc/bindings";
import { useQuery } from "@tanstack/react-query";
import { useCallback, useState } from "react";
import { DropZone } from "./DropZone";
import { Leaderboard } from "./Leaderboard";
import { ModellingQualityBadge } from "./ModellingQualityBadge";
import { ProgressIndicator } from "./ProgressIndicator";
import { ReportDetail } from "./ReportDetail";
import { classifyIngestError } from "./types";
import { useImportedReports } from "./useImportedReports";
import { useIngestReport } from "./useIngestReport";
import { useReportDetail } from "./useReportDetail";

const DEFAULT_FLOOR = 90;

export function LabView() {
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const reports = useImportedReports();
  const detail = useReportDetail(selectedId);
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

  const handleIngest = useCallback(
    (path: string) => {
      ingest.mutate(path, {
        onSuccess: (outcome) => {
          if (outcome && "id" in outcome) {
            setSelectedId(outcome.id);
          }
        },
      });
    },
    [ingest],
  );

  const floor = floorQ.data ?? DEFAULT_FLOOR;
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

      <Leaderboard
        rows={rows}
        floor={floor}
        selectedId={selectedId}
        onSelect={setSelectedId}
        BadgeComponent={ModellingQualityBadge}
      />

      {selectedId && detail.data && <ReportDetail detail={detail.data} floor={floor} />}

      <ProgressIndicator />
    </div>
  );
}

export default LabView;
