/**
 * Plan 02-04 — SeasonStateMachine.
 *
 * Composes PhaseIndicator + the single valid Advance button for the
 * current season phase. Invalid transitions are impossible because the
 * UI only renders the valid intent.
 *
 * Below the phase indicator, shows a short description of what the
 * Advance action will do (keyed by intent from ADVANCE_INTENT_LABELS).
 */
import { ADVANCE_INTENT_LABELS, PHASE_LABELS, validNextIntents } from "./types";
import type { SeasonPhase } from "./types";
import { PhaseIndicator } from "./PhaseIndicator";
import { useAdvanceSeason } from "./useAdvanceSeason";

export interface SeasonStateMachineProps {
  seasonId: string;
  currentPhase: SeasonPhase;
}

export function SeasonStateMachine({ seasonId, currentPhase }: SeasonStateMachineProps) {
  const advanceMutation = useAdvanceSeason();
  const nextIntents = validNextIntents(currentPhase);
  const nextIntent = nextIntents[0] ?? null;

  function handleAdvance() {
    if (!nextIntent) return;
    advanceMutation.mutate({
      seasonId,
      intent: nextIntent,
      actor: "user",
      notes: null,
    });
  }

  return (
    <div className="phalanx-season-state" data-testid="season-state-machine">
      <div className="phalanx-season-state__phase-header">
        <span className="phalanx-toolbar__title" style={{ fontSize: "0.85rem" }}>
          Current phase: {PHASE_LABELS[currentPhase]}
        </span>
      </div>

      <PhaseIndicator currentPhase={currentPhase} />

      <div className="phalanx-season-state__advance">
        {nextIntent ? (
          <>
            <button
              type="button"
              className="phalanx-btn-primary"
              onClick={handleAdvance}
              disabled={advanceMutation.isPending}
              aria-disabled={advanceMutation.isPending}
              data-testid="advance-button"
              data-intent={nextIntent}
            >
              {advanceMutation.isPending ? "Advancing…" : `Advance →`}
            </button>
            <span className="phalanx-season-state__advance-desc" data-testid="advance-desc">
              {ADVANCE_INTENT_LABELS[nextIntent]}
            </span>
          </>
        ) : (
          <span className="phalanx-season-state__advance-desc">
            Season is in final state. No further advances available.
          </span>
        )}
      </div>

      {advanceMutation.isError && (
        <div role="alert" className="phalanx-yaml-mode__error" data-testid="advance-error">
          <span className="phalanx-yaml-mode__error-title">Advance failed</span>
          <pre className="phalanx-yaml-mode__error-body">{advanceMutation.error?.message}</pre>
        </div>
      )}
    </div>
  );
}

export default SeasonStateMachine;
