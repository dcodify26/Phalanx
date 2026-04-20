/**
 * Plan 02-04 — Top3SelectionPanel.
 *
 * Visible when currentPhase is top3_selection or later. For v1,
 * displays a placeholder with the selection criteria reminder.
 * Phase 4 wires the actual selected submissions when select_top3_for_season
 * populates the scores table with final_score-ranked results.
 */
import type { SeasonPhase } from "./types";

const PHASES_THAT_HAVE_TOP3: SeasonPhase[] = ["top3_selection", "forward_test", "settlement"];

export interface Top3SelectionPanelProps {
  currentPhase: SeasonPhase;
}

export function Top3SelectionPanel({ currentPhase }: Top3SelectionPanelProps) {
  if (!PHASES_THAT_HAVE_TOP3.includes(currentPhase)) {
    return null;
  }

  return (
    <div className="phalanx-top3-panel" data-testid="top3-panel">
      <h3 className="phalanx-top3-panel__title">Top-3 Selection</h3>
      <p className="phalanx-top3-panel__empty" data-testid="top3-criteria">
        Top-3 selection requires: highest composite score AND ≥70% positive OOS windows AND
        parameter sensitivity within tolerance.
        <br />
        <br />
        Phase 4 wires the &apos;Start Season&apos; wizard and populates this panel with the actual
        selected strategies.
      </p>
    </div>
  );
}

export default Top3SelectionPanel;
