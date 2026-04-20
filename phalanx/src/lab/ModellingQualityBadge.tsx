/**
 * Plan 01-04 — ModellingQualityBadge (INGEST-10).
 *
 * Three-state badge:
 *   pct >= floor       → gold/green   "Tournament"     — tournament-grade
 *   25 <= pct < floor  → amber        "Lab-only"       — below tournament floor
 *   pct < 25           → red          "Synthetic"      — backtest may be fiction
 *
 * The floor is configurable (Config.tournament.modelling_quality_floor_pct,
 * default 90.0; surfaced via commands.getModellingQualityFloor). The
 * 25% lower bound is hardcoded per CONTEXT decision (synthetic-tick
 * failure mode from PITFALLS.md).
 */
export interface ModellingQualityBadgeProps {
  pct: number;
  floor: number;
}

export function ModellingQualityBadge({ pct, floor }: ModellingQualityBadgeProps) {
  const display = `${pct.toFixed(2)}%`;

  if (pct >= floor) {
    return (
      <span
        className="phalanx-mq phalanx-mq--tournament-grade"
        data-testid="modelling-quality-badge"
        data-state="tournament-grade"
        title="Tournament-grade modelling quality"
      >
        Tournament {display}
      </span>
    );
  }
  if (pct >= 25) {
    return (
      <span
        className="phalanx-mq phalanx-mq--lab-only"
        data-testid="modelling-quality-badge"
        data-state="lab-only"
        title={`Below Tournament floor (\u2265${floor}%)`}
      >
        Lab-only {display}
      </span>
    );
  }
  return (
    <span
      className="phalanx-mq phalanx-mq--synthetic-warning"
      data-testid="modelling-quality-badge"
      data-state="synthetic-warning"
      title="Synthetic ticks \u2014 backtest may be fiction"
    >
      Synthetic {display}
    </span>
  );
}

export default ModellingQualityBadge;
