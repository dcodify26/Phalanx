/**
 * Plan 01-04 — Lab-local types.
 *
 * IngestProgress mirrors the Rust enum at
 * `phalanx/src-tauri/src/services/ingest.rs::IngestProgress`. Plan 01-03
 * also surfaces this through the type-marker command in bindings.ts (so
 * `import type { IngestProgress } from "@/ipc/bindings"` works), but
 * we re-declare here so frontend code never has to peek at the
 * type-marker command and the Lab module is self-documenting.
 *
 * If you change either side, change the other in the SAME commit.
 *
 * Six stages, in canonical order:
 *   reading -> hashing -> parsing -> persisting -> done
 *   (or)   reading -> hashing -> already_imported  (dedup short-circuit)
 */
export type IngestStage =
  | "reading"
  | "hashing"
  | "parsing"
  | "persisting"
  | "done"
  | "already_imported";

export type IngestProgress =
  | { stage: "reading"; file: string }
  | { stage: "hashing"; file: string; bytes: number }
  | { stage: "parsing"; file: string }
  | { stage: "persisting"; file: string }
  | { stage: "done"; file: string; id: string; kind: "single" | "optimization" }
  | { stage: "already_imported"; file: string; id: string; kind: "single" | "optimization" };

/** Canonical Tauri event name for ingest progress (mirrors Rust const). */
export const INGEST_PROGRESS_EVENT = "phalanx://ingest-progress";

/**
 * Plan 02-04 — Canonical Tauri event name for score-complete.
 * Emitted by services::scoring::score_run_async when eager scoring
 * finishes. The Lab leaderboard's TanStack Query listener invalidates
 * ['score-breakdown', run_id] AND ['imported-reports'] on receipt.
 *
 * If you change this constant, change the Rust SCORE_COMPLETE_EVENT
 * in the same commit.
 */
export const SCORE_COMPLETE_EVENT = "phalanx://score-complete";

/** Known AppError reason substrings the UI substring-matches against. */
export const APP_ERROR_REASONS = {
  tradeCountMismatch: "trade-count mismatch",
  parserError: "Parser error",
  alreadyImported: "Source already imported",
  ioError: "IO error",
  notHtm: "Not an .htm/.html file",
  database: "Database error",
} as const;

/** Best-effort, human-readable label for a known AppError substring. */
export function classifyIngestError(message: string): string {
  if (message.includes(APP_ERROR_REASONS.tradeCountMismatch)) {
    return "Trade-count mismatch — the parsed table did not match the header total. Phalanx refuses silently-bad data.";
  }
  if (message.includes(APP_ERROR_REASONS.parserError)) {
    return `Parser error — couldn't read this report. ${message}`;
  }
  if (message.includes(APP_ERROR_REASONS.alreadyImported)) {
    return "Source already imported.";
  }
  if (message.includes(APP_ERROR_REASONS.notHtm)) {
    return "Phalanx only ingests MT4 Strategy Tester .htm reports.";
  }
  if (message.includes(APP_ERROR_REASONS.ioError)) {
    return "Couldn't read file — it may have moved or been deleted.";
  }
  if (message.includes(APP_ERROR_REASONS.database)) {
    return "Database error — please report this. The file was not stored.";
  }
  return message;
}
