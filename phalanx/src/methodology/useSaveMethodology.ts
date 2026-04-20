/**
 * Plan 02-04 — Methodology save + live-validate hooks.
 *
 * `useSaveMethodology(id)` — TanStack Mutation that calls the Plan
 * 02-01 `saveMethodology` Tauri command and invalidates both
 * ['methodologies'] and ['methodologies', id] on success.
 *
 * `useValidateMethodologyText()` — debounced (500ms) hook that calls
 * `validateMethodologyText` and returns the validation state. The
 * YamlMode editor uses this to gate the Save button and show inline
 * error banners.
 */
import { commands } from "@/ipc/bindings";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useCallback, useRef, useState } from "react";
import type { Methodology, ValidationState } from "./types";

// ─── Save mutation ────────────────────────────────────────────────────────────

export function useSaveMethodology(id: string) {
  const queryClient = useQueryClient();

  return useMutation<Methodology, Error, string>({
    mutationFn: async (yamlText: string) => {
      const res = await commands.saveMethodology(id, yamlText);
      if (res.status === "error") throw new Error(String(res.error));
      return res.data;
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["methodologies"] });
      queryClient.invalidateQueries({ queryKey: ["methodologies", id] });
    },
  });
}

// ─── Debounced live-validate hook ─────────────────────────────────────────────

export function useValidateMethodologyText() {
  const [state, setState] = useState<ValidationState>({ status: "idle" });
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const validate = useCallback((yamlText: string) => {
    if (timerRef.current !== null) {
      clearTimeout(timerRef.current);
    }
    setState({ status: "validating" });

    timerRef.current = setTimeout(async () => {
      try {
        const res = await commands.validateMethodologyText(yamlText);
        if (res.status === "ok") {
          setState({ status: "valid" });
        } else {
          setState({ status: "invalid", error: String(res.error) });
        }
      } catch (e) {
        setState({ status: "invalid", error: String(e) });
      }
    }, 500);
  }, []);

  return { state, validate };
}
