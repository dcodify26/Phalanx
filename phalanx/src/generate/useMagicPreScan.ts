/**
 * Plan 03-04 — Magic pre-scan on-demand hook.
 *
 * Exposes the `run_magic_pre_scan` command as a TanStack mutation.
 * The pre-scan also runs at bringup (Task 1 wired it), so this hook
 * is for on-demand re-runs (e.g., from a Settings page).
 */
import { commands } from "@/ipc/bindings";
import { useMutation } from "@tanstack/react-query";
import type { PreScanReport } from "./types";

function throwOnError<T>(
  res: { status: "ok"; data: T } | { status: "error"; error: string },
): T {
  if (res.status === "error") throw new Error(String(res.error));
  return res.data;
}

/**
 * On-demand MT4/Experts/ re-scan mutation.
 *
 * Returns a `PreScanReport` with counts of files scanned, skipped,
 * and magic numbers reserved.
 */
export function useMagicPreScan() {
  return useMutation<PreScanReport, Error, void>({
    mutationFn: async () => {
      const res = await commands.runMagicPreScan();
      return throwOnError(res);
    },
  });
}
