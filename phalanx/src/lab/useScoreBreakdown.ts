/**
 * Plan 02-04 — useScoreBreakdown hook.
 *
 * TanStack Query wrapper around commands.getScoreBreakdown, keyed by
 * run id. Returns null while scoring is in-flight (before the eager
 * scorer's tokio::spawn task completes), so the UI can render a
 * skeleton.
 *
 * Event listener wiring:
 *   The phalanx://score-complete event is listened to from LabView.tsx
 *   (always mounted in the Lab route) via a single useEffect. When the
 *   event fires for payload.run_id, it invalidates both:
 *     - ['score-breakdown', payload.run_id]  — refreshes the breakdown panel
 *     - ['imported-reports']                 — refreshes the Score column in the leaderboard
 *
 *   This hook itself does NOT register the listener — that would cause
 *   one subscription per Leaderboard row. The singleton listener is
 *   in LabView.tsx.
 */
import { commands } from "@/ipc/bindings";
import type { ScoreBreakdownView } from "@/ipc/bindings";
import { useQuery } from "@tanstack/react-query";

export function useScoreBreakdown(runId: string | null) {
  return useQuery<ScoreBreakdownView | null, Error>({
    queryKey: ["score-breakdown", runId],
    queryFn: async () => {
      const res = await commands.getScoreBreakdown(runId!);
      if (res.status === "error") throw new Error(String(res.error));
      return res.data;
    },
    enabled: !!runId,
    // Score breakdown is stable once computed; stale after 5 minutes.
    staleTime: 5 * 60 * 1000,
  });
}
