import { commands } from "@/ipc/bindings";
import { useMutation, useQueryClient } from "@tanstack/react-query";

/**
 * Plan 01-04 — TanStack Query mutation wrapping `commands.ingestReport`.
 *
 * On success (`status === "ok"`), invalidates the imported-reports
 * query so the leaderboard refetches. On error returns the AppError
 * string verbatim — the caller substring-matches via the helpers in
 * `./types.ts`.
 *
 * Note: `commands.ingestReport` returns the typed-error wrapper
 * `{ status: "ok"; data: IngestOutcome } | { status: "error"; error: string }`
 * (per Plan 00-05's typedError pattern); we throw on the error branch
 * so the mutation's `error` state surfaces the message in the UI.
 */
export function useIngestReport() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: async (filePath: string) => {
      const res = await commands.ingestReport(filePath);
      if (res.status === "error") {
        throw new Error(String(res.error));
      }
      return res.data;
    },
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["imported-reports"] });
    },
  });
}
