/**
 * Plan 02-04 — useSeasons hook.
 *
 * TanStack Query wrapper around commands.listSeasons.
 * Stale after 30 seconds — seasons change slowly.
 */
import { commands } from "@/ipc/bindings";
import { useQuery } from "@tanstack/react-query";
import type { SeasonView } from "./types";

function throwOnError<T>(res: { status: "ok"; data: T } | { status: "error"; error: string }): T {
  if (res.status === "error") throw new Error(String(res.error));
  return res.data;
}

export function useSeasons() {
  return useQuery<SeasonView[], Error>({
    queryKey: ["seasons"],
    queryFn: async () => {
      const res = await commands.listSeasons();
      return throwOnError(res);
    },
    staleTime: 30_000,
  });
}
