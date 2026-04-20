/**
 * Plan 03-04 — Generate module local types.
 *
 * Re-exports the IPC types for module-local convenience. Adds UI-only
 * types for form state and the generate flow.
 */
export type { GeneratePreview, Methodology, Parameter, ParameterKind, PreScanReport } from "@/ipc/bindings";

/** Raw parameter value — can be string, number, or boolean from the form. */
export type ParamValue = string | number | boolean;

/** Form state for the generate route. */
export type GenerateFormState = {
  traderId: string;
  traderName: string;
  methodologyId: string | null;
  paramValues: Record<string, ParamValue>;
};

/** States for the generate flow. */
export type GenerateFlowState =
  | { stage: "idle" }
  | { stage: "previewing" }
  | { stage: "preview_ready" }
  | { stage: "confirming" }
  | { stage: "writing" }
  | { stage: "done"; eaFileId: string }
  | { stage: "error"; message: string };
