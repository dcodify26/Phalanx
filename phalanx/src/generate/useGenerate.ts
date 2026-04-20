/**
 * Plan 03-04 — Generate TanStack mutation hooks.
 *
 * Three mutations:
 *   - `usePreview()` — calls `generatePreview` with the current form state.
 *     Debounced at 500 ms from the component layer (NOT inside this hook).
 *   - `useConfirm()` — calls `generateConfirm` with the full preview + context.
 *   - `useCancel()` — calls `generateCancel` with the magic number to revoke.
 */
import { commands } from "@/ipc/bindings";
import { useMutation } from "@tanstack/react-query";
import type { GeneratePreview } from "./types";

function throwOnError<T>(
  res: { status: "ok"; data: T } | { status: "error"; error: string },
): T {
  if (res.status === "error") throw new Error(String(res.error));
  return res.data;
}

/** Args for generate_preview. */
export type PreviewArgs = {
  traderId: string;
  traderName: string;
  methodologyId: string;
  paramValues: Record<string, unknown>;
};

/** Args for generate_confirm. */
export type ConfirmArgs = {
  preview: GeneratePreview;
  traderId: string;
  methodologyId: string;
  eaFilename: string;
};

/**
 * Mutation hook for `generate_preview`.
 *
 * The magic number is allocated server-side before render. Call
 * `useCancel()` if the user closes the modal without confirming.
 */
export function usePreview() {
  return useMutation<GeneratePreview, Error, PreviewArgs>({
    mutationFn: async (args: PreviewArgs) => {
      const res = await commands.generatePreview(
        args.traderId,
        args.traderName,
        args.methodologyId,
        JSON.stringify(args.paramValues),
      );
      return throwOnError(res);
    },
  });
}

/**
 * Mutation hook for `generate_confirm`.
 *
 * Returns the new `ea_files` row ID (UUIDv7 string) on success.
 */
export function useConfirm() {
  return useMutation<string, Error, ConfirmArgs>({
    mutationFn: async (args: ConfirmArgs) => {
      const res = await commands.generateConfirm(
        args.preview,
        args.traderId,
        args.methodologyId,
        args.eaFilename,
      );
      return throwOnError(res);
    },
  });
}

/**
 * Mutation hook for `generate_cancel`.
 *
 * Soft-deletes the magic number so the next generate allocates MAX+1,
 * never reusing the cancelled slot.
 */
export function useCancel() {
  return useMutation<null, Error, number>({
    mutationFn: async (magic: number) => {
      const res = await commands.generateCancel(magic);
      return throwOnError(res);
    },
  });
}
