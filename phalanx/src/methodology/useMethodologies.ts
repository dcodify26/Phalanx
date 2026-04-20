/**
 * Plan 02-04 — Methodology query hooks.
 *
 * TanStack Query wrappers around the Plan 02-01 Tauri commands.
 * - `useMethodologies()` — full registry list; stale after 5 minutes.
 * - `useMethodology(id)` — single methodology; disabled when id is null.
 */
import { commands } from "@/ipc/bindings";
import { useQuery } from "@tanstack/react-query";
import type { Methodology } from "./types";

function throwOnError<T>(res: { status: "ok"; data: T } | { status: "error"; error: string }): T {
  if (res.status === "error") throw new Error(String(res.error));
  return res.data;
}

export function useMethodologies() {
  return useQuery<Methodology[], Error>({
    queryKey: ["methodologies"],
    queryFn: async () => {
      const res = await commands.listMethodologies();
      return throwOnError(res);
    },
    staleTime: 5 * 60 * 1000, // 5 minutes
  });
}

export function useMethodology(id: string | null) {
  return useQuery<Methodology, Error>({
    queryKey: ["methodologies", id],
    queryFn: async () => {
      const res = await commands.getMethodology(id!);
      return throwOnError(res);
    },
    enabled: !!id,
    staleTime: 5 * 60 * 1000,
  });
}
