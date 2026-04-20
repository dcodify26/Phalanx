/**
 * Plan 01-04 — Leaderboard.
 *
 * Single row per imported BacktestRunSummary. Phase 1 typically shows
 * one row at a time, but renders N if the user imports multiple.
 * Multi-row sorting / filtering is a Phase 2 / 4 deliverable.
 *
 * Click anywhere on a row to select it; the parent renders the
 * `<ReportDetail />` for the selected id.
 */
import type { BacktestRunSummary } from "@/ipc/bindings";
import type { ComponentType } from "react";
import { useScoreBreakdown } from "./useScoreBreakdown";

export interface LeaderboardProps {
  rows: BacktestRunSummary[];
  floor: number;
  selectedId: string | null;
  onSelect: (id: string) => void;
  /** Inject the ModellingQualityBadge (lets tests use a fake). */
  BadgeComponent: ComponentType<{ pct: number; floor: number }>;
}

function fmtMoney(s: string): string {
  const n = Number.parseFloat(s);
  if (!Number.isFinite(n)) return s;
  const sign = n < 0 ? "-" : "";
  const abs = Math.abs(n);
  return `${sign}$${abs.toLocaleString(undefined, { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
}

function fmtPct(n: number): string {
  return `${n.toFixed(2)}%`;
}

function fmtDate(iso: string): string {
  try {
    return new Date(iso).toLocaleString(undefined, {
      year: "numeric",
      month: "short",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });
  } catch {
    return iso;
  }
}

/** Per-row score cell. Uses useScoreBreakdown keyed by runId. */
function ScoreCell({ runId }: { runId: string }) {
  const query = useScoreBreakdown(runId);

  if (query.isPending || query.data === undefined) {
    return (
      <span style={{ color: "#606060", fontStyle: "italic", fontSize: "0.75rem" }}>…</span>
    );
  }

  if (query.data === null) {
    return (
      <span
        style={{ color: "#606060", fontStyle: "italic", fontSize: "0.75rem" }}
        data-testid="score-computing"
        title="Score is being computed"
      >
        computing
      </span>
    );
  }

  const score = query.data.final_score;
  if (score === null) {
    return <span style={{ color: "#606060" }}>—</span>;
  }

  return (
    <span
      style={{
        color: "var(--color-phalanx-gold, #c9a84a)",
        fontVariantNumeric: "tabular-nums",
        fontWeight: 600,
      }}
      data-testid="score-value"
    >
      {score.toFixed(3)}
    </span>
  );
}

export function Leaderboard({ rows, floor, selectedId, onSelect, BadgeComponent }: LeaderboardProps) {
  if (rows.length === 0) {
    return (
      <div className="phalanx-leaderboard__empty" data-testid="leaderboard-empty">
        No reports imported yet — drop a Strategy Tester .htm to start.
      </div>
    );
  }

  return (
    <div className="overflow-auto" data-testid="leaderboard">
      <table className="phalanx-leaderboard">
        <thead>
          <tr>
            <th>Broker</th>
            <th>Symbol</th>
            <th>Period</th>
            <th>Quality</th>
            <th>Net Profit</th>
            <th>Trades</th>
            <th>Max DD</th>
            <th>Score</th>
            <th>Imported</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr
              key={row.id}
              data-testid="leaderboard-row"
              data-row-id={row.id}
              data-selected={selectedId === row.id ? "true" : "false"}
              onClick={() => onSelect(row.id)}
              onKeyDown={(e) => {
                if (e.key === "Enter" || e.key === " ") {
                  e.preventDefault();
                  onSelect(row.id);
                }
              }}
              tabIndex={0}
              role="button"
              aria-label={`Open report ${row.broker_label} ${row.symbol}`}
            >
              <td>{row.broker_label}</td>
              <td>{row.symbol}</td>
              <td>{row.period_label}</td>
              <td>
                <BadgeComponent pct={row.modelling_quality_pct} floor={floor} />
              </td>
              <td>{fmtMoney(row.total_net_profit)}</td>
              <td>{row.total_trades}</td>
              <td>{fmtPct(row.maximal_drawdown_pct)}</td>
              <td><ScoreCell runId={row.id} /></td>
              <td>{fmtDate(row.created_at)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export default Leaderboard;
