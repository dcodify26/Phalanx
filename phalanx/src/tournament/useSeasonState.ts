/**
 * Plan 02-04 — useSeasonState hook.
 *
 * TanStack Query wrapper around commands.getSeasonState.
 * Disabled when seasonId is null.
 */
import { commands } from "@/ipc/bindings";
import { useQuery } from "@tanstack/react-query";
import type { SeasonStateView } from "./types";

function throwOnError<T>(res: { status: "ok"; data: T } | { status: "error"; error: string }): T {
  if (res.status === "error") throw new Error(String(res.error));
  return res.data;
}

export function useSeasonState(seasonId: string | null) {
  return useQuery<SeasonStateView, Error>({
    queryKey: ["season-state", seasonId],
    queryFn: async () => {
      const res = await commands.getSeasonState(seasonId!);
      return throwOnError(res);
    },
    enabled: !!seasonId,
    staleTime: 5_000,
  });
}
