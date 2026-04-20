/**
 * Plan 02-04 — Tournament module local types.
 *
 * Re-exports bindings types + a local helper function for the UI's
 * state-machine affordances.
 *
 * DESIGN NOTE: `validNextIntents` is mirrored frontend-side ONLY for UI
 * affordances — the backend is the source of truth and will reject any
 * invalid transition. If the backend ever adds a new phase transition,
 * this function must be updated to match; but a backend validation
 * failure on an "invalid" intent is still handled gracefully by the
 * `useAdvanceSeason` mutation's error path.
 */
export type {
  AdvanceIntent,
  AuditView,
  SeasonPhase,
  SeasonStateView,
  SeasonView,
  TransitionView,
} from "@/ipc/bindings";

import type { AdvanceIntent, SeasonPhase } from "@/ipc/bindings";

/**
 * Returns the single valid AdvanceIntent for the current phase.
 *
 * The state machine has exactly one valid forward transition from each phase.
 * `settlement` can also reopen (backwards transition).
 *
 * Returns `null` for unknown phases (defensive — should never happen
 * in practice given a correctly-typed bindings.ts SeasonPhase enum).
 */
export function validNextIntents(phase: SeasonPhase): AdvanceIntent[] {
  switch (phase) {
    case "submissions":
      return ["close_submissions"];
    case "backtesting":
      return ["finish_backtests"];
    case "judging":
      return ["select_top3"];
    case "top3_selection":
      return ["attach_forward_test"];
    case "forward_test":
      return ["settle"];
    case "settlement":
      return ["reopen"];
    default: {
      // Exhaustive check — TypeScript will catch if SeasonPhase gains
      // a new variant that isn't handled here.
      const _exhaustive: never = phase;
      return [];
    }
  }
}

/** Human-readable description for each AdvanceIntent. */
export const ADVANCE_INTENT_LABELS: Record<AdvanceIntent, string> = {
  close_submissions: "Close submissions and start backtesting",
  finish_backtests: "All backtests complete — open judging",
  open_judging: "Open judging window",
  select_top3: "Select top-3 and move to forward-test",
  attach_forward_test: "Attach forward-test account",
  settle: "Settle the season",
  reopen: "Reopen for a new cycle",
};

/** Human-readable phase labels for display. */
export const PHASE_LABELS: Record<SeasonPhase, string> = {
  submissions: "Submissions",
  backtesting: "Backtesting",
  judging: "Judging",
  top3_selection: "Top-3 Selection",
  forward_test: "Forward Test",
  settlement: "Settlement",
};

/** Phase order for rendering the state machine. */
export const PHASE_ORDER: SeasonPhase[] = [
  "submissions",
  "backtesting",
  "judging",
  "top3_selection",
  "forward_test",
  "settlement",
];
