import { type BacktestRunSummary, commands } from "@/ipc/bindings";
import { useQuery } from "@tanstack/react-query";

/**
 * Plan 01-04 — TanStack Query for the leaderboard's recent runs.
 * Cache key invalidated by useIngestReport on a successful ingest.
 */
export function useImportedReports() {
  return useQuery<BacktestRunSummary[], Error>({
    queryKey: ["imported-reports"],
    queryFn: async () => {
      const res = await commands.listRecentRuns(50);
      if (res.status === "error") {
        throw new Error(String(res.error));
      }
      return res.data;
    },
    staleTime: 5_000,
  });
}
