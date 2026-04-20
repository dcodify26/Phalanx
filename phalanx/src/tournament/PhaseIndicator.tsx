/**
 * Plan 02-04 — PhaseIndicator.
 *
 * Renders the 6-phase state machine as a horizontal chip row:
 *   - Past phases: muted gold with a check-mark indicator
 *   - Current phase: highlighted gold-active
 *   - Future phases: muted / inactive
 *
 * Chips are connected by a thin horizontal line.
 * Keyboard accessible (role="list" with informational roles on chips).
 */
import { PHASE_LABELS, PHASE_ORDER } from "./types";
import type { SeasonPhase } from "./types";

export interface PhaseIndicatorProps {
  currentPhase: SeasonPhase;
}

export function PhaseIndicator({ currentPhase }: PhaseIndicatorProps) {
  const currentIdx = PHASE_ORDER.indexOf(currentPhase);

  return (
    <div className="phalanx-phase-indicator" role="list" aria-label="Season phases">
      {PHASE_ORDER.map((phase, idx) => {
        const isPast = idx < currentIdx;
        const isActive = idx === currentIdx;

        const chipClass = [
          "phalanx-phase-chip",
          isPast ? "phalanx-phase-chip--past" : "",
          isActive ? "phalanx-phase-chip--active" : "",
        ]
          .filter(Boolean)
          .join(" ");

        return (
          <div key={phase} className={chipClass} role="listitem" data-testid={`phase-chip-${phase}`}>
            <span
              className="phalanx-phase-chip__label"
              aria-current={isActive ? "step" : undefined}
              title={isActive ? `Current phase: ${PHASE_LABELS[phase]}` : PHASE_LABELS[phase]}
            >
              {isPast ? "✓ " : ""}
              {PHASE_LABELS[phase]}
            </span>
            {idx < PHASE_ORDER.length - 1 && (
              <span
                className="phalanx-phase-chip__connector"
                role="presentation"
                aria-hidden
              />
            )}
          </div>
        );
      })}
    </div>
  );
}

export default PhaseIndicator;
