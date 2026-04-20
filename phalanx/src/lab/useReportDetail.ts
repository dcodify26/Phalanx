import { type BacktestRunDetail, commands } from "@/ipc/bindings";
import { useQuery } from "@tanstack/react-query";

/**
 * Plan 01-04 — TanStack Query for a single report's full detail.
 * Disabled when `id` is null (no row selected).
 */
export function useReportDetail(id: string | null) {
  return useQuery<BacktestRunDetail | null, Error>({
    queryKey: ["report-detail", id],
    queryFn: async () => {
      if (!id) return null;
      const res = await commands.getRun(id);
      if (res.status === "error") {
        throw new Error(String(res.error));
      }
      return res.data as BacktestRunDetail | null;
    },
    enabled: !!id,
  });
}
