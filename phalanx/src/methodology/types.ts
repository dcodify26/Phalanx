/**
 * Plan 02-04 — Methodology module local types.
 *
 * Re-exports the IPC types for module-local convenience. Plan 02-01's
 * typed bindings are the source of truth; this file just re-packages
 * them behind a shorter import path and adds UI-only types.
 */
export type { Citation, CitationKind, Family, Methodology, Parameter, ParameterKind, RiskHints, Timeframe } from "@/ipc/bindings";

/** Which editing mode the MethodologyEditor is in. */
export type EditorMode = "form" | "yaml";

/**
 * Live validation state. Populated by the debounced
 * validateMethodologyText Tauri command call.
 */
export type ValidationState =
  | { status: "idle" }
  | { status: "validating" }
  | { status: "valid" }
  | { status: "invalid"; error: string };
