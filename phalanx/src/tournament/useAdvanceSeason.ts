/**
 * Plan 02-04 — useAdvanceSeason mutation hook.
 *
 * TanStack Mutation wrapper around commands.advanceSeason.
 * On success, invalidates ['season-state', seasonId] AND ['seasons']
 * so both the detail view and the season list reflect the new phase.
 */
import { commands } from "@/ipc/bindings";
import type { AdvanceIntent } from "@/ipc/bindings";
import { useMutation, useQueryClient } from "@tanstack/react-query";

export interface AdvanceSeasonInput {
  seasonId: string;
  intent: AdvanceIntent;
  actor: string;
  notes: string | null;
}

export function useAdvanceSeason() {
  const queryClient = useQueryClient();

  return useMutation<string, Error, AdvanceSeasonInput>({
    mutationFn: async ({ seasonId, intent, actor, notes }) => {
      const res = await commands.advanceSeason(seasonId, intent, actor, notes);
      if (res.status === "error") throw new Error(String(res.error));
      return res.data;
    },
    onSuccess: (_data, vars) => {
      queryClient.invalidateQueries({ queryKey: ["season-state", vars.seasonId] });
      queryClient.invalidateQueries({ queryKey: ["seasons"] });
    },
  });
}
