/**
 * Plan 01-04 — ReportDetail.
 *
 * Split panel: header (broker / symbol / period / modelling-quality
 * badge) + summary card + EquityCurveChart + TradeList. Full-screen
 * toggle hides the trade list and expands the chart.
 */
import type { BacktestRunDetail } from "@/ipc/bindings";
import { useState } from "react";
import { EquityCurveChart } from "./EquityCurveChart";
import { ModellingQualityBadge } from "./ModellingQualityBadge";
import { ScoreBreakdownPanel } from "./ScoreBreakdownPanel";
import { TradeList } from "./TradeList";

export interface ReportDetailProps {
  detail: BacktestRunDetail;
  floor: number;
}

function fmtMoney(s: string | null | undefined): string {
  if (s === null || s === undefined) return "—";
  const n = Number.parseFloat(s);
  if (!Number.isFinite(n)) return s;
  const sign = n < 0 ? "-" : "";
  const abs = Math.abs(n);
  return `${sign}$${abs.toLocaleString(undefined, { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
}

function fmtPct(n: number | null | undefined): string {
  if (n === null || n === undefined || !Number.isFinite(n)) return "—";
  return `${n.toFixed(2)}%`;
}

function profitClass(s: string): string {
  const n = Number.parseFloat(s);
  return n >= 0 ? "phalanx-summary-card__profit" : "phalanx-summary-card__loss";
}

function SummaryCard({ detail }: { detail: BacktestRunDetail }) {
  return (
    <dl className="phalanx-summary-card" data-testid="report-summary-card">
      <div>
        <dt>Initial deposit</dt>
        <dd>{fmtMoney(detail.initial_deposit)}</dd>
      </div>
      <div>
        <dt>Net profit</dt>
        <dd className={profitClass(detail.summary.total_net_profit)}>
          {fmtMoney(detail.summary.total_net_profit)}
        </dd>
      </div>
      <div>
        <dt>Gross profit</dt>
        <dd>{fmtMoney(detail.gross_profit)}</dd>
      </div>
      <div>
        <dt>Gross loss</dt>
        <dd>{fmtMoney(detail.gross_loss)}</dd>
      </div>
      <div>
        <dt>Profit factor</dt>
        <dd>{detail.profit_factor ?? "—"}</dd>
      </div>
      <div>
        <dt>Expected payoff</dt>
        <dd>{detail.expected_payoff ? fmtMoney(detail.expected_payoff) : "—"}</dd>
      </div>
      <div>
        <dt>Max drawdown</dt>
        <dd className="phalanx-summary-card__loss">
          {fmtMoney(detail.maximal_drawdown_abs)} ({fmtPct(detail.summary.maximal_drawdown_pct)})
        </dd>
      </div>
      <div>
        <dt>Total trades</dt>
        <dd>{detail.summary.total_trades}</dd>
      </div>
      <div>
        <dt>Sharpe ratio</dt>
        <dd>{detail.sharpe_ratio ?? "—"}</dd>
      </div>
      <div>
        <dt>Spread</dt>
        <dd>{detail.spread_label}</dd>
      </div>
    </dl>
  );
}

export function ReportDetail({ detail, floor }: ReportDetailProps) {
  const [fullScreen, setFullScreen] = useState(false);
  const summary = detail.summary;

  return (
    <article className="phalanx-report-detail" data-testid="report-detail">
      <header className="phalanx-report-detail__header">
        <h2>
          {summary.broker_label} — {summary.symbol}
        </h2>
        <p className="text-neutral-400 text-xs">{summary.period_label}</p>
        <ModellingQualityBadge pct={summary.modelling_quality_pct} floor={floor} />
        <button
          type="button"
          className="phalanx-btn-secondary"
          onClick={() => setFullScreen((v) => !v)}
          data-testid="report-detail-fullscreen-toggle"
        >
          {fullScreen ? "Show trade list" : "Full-screen chart"}
        </button>
      </header>
      <section className="phalanx-report-detail__top">
        <SummaryCard detail={detail} />
        <EquityCurveChart points={detail.equity_points} fullScreen={fullScreen} />
      </section>
      {/* Plan 02-04: Score Breakdown panel embedded below the equity chart. */}
      <section className="phalanx-report-detail__score">
        <ScoreBreakdownPanel runId={summary.id} />
      </section>

      {!fullScreen && (
        <section className="phalanx-report-detail__bottom">
          <TradeList trades={detail.trades} />
        </section>
      )}
    </article>
  );
}

export default ReportDetail;
