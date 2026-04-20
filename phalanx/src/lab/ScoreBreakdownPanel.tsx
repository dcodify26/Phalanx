/**
 * Plan 02-04 — ScoreBreakdownPanel.
 *
 * Embedded in ReportDetail.tsx, below the equity chart.
 *
 * Props: { runId: string }
 *
 * Loading state: skeleton with "Computing score..." copy.
 *
 * Loaded state:
 *   - Header: final_score (large, gold) + is_score (smaller, muted).
 *   - Recharts BarChart (horizontal layout) with one bar per component:
 *       Log R², Sharpe, Sortino, Calmar, Ulcer Index, Monthly Consistency,
 *       Tail-risk Penalty.
 *     Bar colour: gold for positive contribution, red for tail-risk penalty.
 *     Tooltip: raw value, weight, contribution.
 *   - Structural-risk section: 3 sub-checks (martingale, grid,
 *     asymmetric payoff) as pass/fail badges with detail on title hover.
 *   - Lab-mode warning banner if structural_filter.passed === false.
 *
 * The breakdown_json field is a raw JSON string (per Plan 02-02 contract).
 * We parse it here. If parsing fails, show an error state.
 *
 * ScoreBreakdown shape (from phalanx-scoring crate, Plan 02-02):
 * {
 *   metrics: { log_r2, sharpe, sortino, calmar, ulcer_index,
 *              monthly_consistency, tail_risk_penalty },
 *   weights: { log_r2, sharpe, sortino, calmar, ulcer_index,
 *              monthly_consistency, tail_risk_penalty },
 *   structural_filter: { passed, checks: [{ name, passed, details }] },
 *   is_score: number | null,
 *   final_score: number | null,
 *   formula_version: number,
 * }
 */
import {
  Bar,
  BarChart,
  CartesianGrid,
  Cell,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { useScoreBreakdown } from "./useScoreBreakdown";

// ─── Types for the parsed breakdown_json ─────────────────────────────────────

interface ComponentMetrics {
  log_r2: number | null;
  sharpe: number | null;
  sortino: number | null;
  calmar: number | null;
  ulcer_index: number | null;
  monthly_consistency: number | null;
  tail_risk_penalty: number;
}

interface ScoringWeights {
  log_r2: number;
  sharpe: number;
  sortino: number;
  calmar: number;
  ulcer_index: number;
  monthly_consistency: number;
  tail_risk_penalty: number;
}

interface RiskFilterCheck {
  name: string;
  passed: boolean;
  details: string;
}

interface RiskFilterReport {
  passed: boolean;
  checks: RiskFilterCheck[];
}

interface ScoreBreakdown {
  metrics: ComponentMetrics;
  weights: ScoringWeights;
  structural_filter: RiskFilterReport;
  is_score: number | null;
  final_score: number | null;
  formula_version: number;
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

const COMPONENT_ORDER: (keyof ComponentMetrics)[] = [
  "log_r2",
  "sharpe",
  "sortino",
  "calmar",
  "ulcer_index",
  "monthly_consistency",
  "tail_risk_penalty",
];

const COMPONENT_LABELS: Record<keyof ComponentMetrics, string> = {
  log_r2: "Log R²",
  sharpe: "Sharpe",
  sortino: "Sortino",
  calmar: "Calmar",
  ulcer_index: "Ulcer",
  monthly_consistency: "Monthly Consistency",
  tail_risk_penalty: "Tail-Risk Penalty",
};

const GOLD = "#c9a84a";
const RED = "#ee5050";

// ─── Sub-components ───────────────────────────────────────────────────────────

function ScoreSkeleton() {
  return (
    <div className="phalanx-score-breakdown phalanx-score-breakdown--loading" data-testid="score-breakdown-skeleton">
      <p style={{ color: "#666", fontStyle: "italic", fontSize: "0.85rem" }}>
        Computing score…
      </p>
    </div>
  );
}

function RiskFilterSection({ filter }: { filter: RiskFilterReport }) {
  return (
    <div className="phalanx-score-breakdown__risk-filter" data-testid="risk-filter-section">
      <h4 className="phalanx-score-breakdown__section-title">Structural Risk Filter</h4>
      <div className="phalanx-score-breakdown__checks">
        {filter.checks.map((check) => (
          <span
            key={check.name}
            className={`phalanx-mq phalanx-score-breakdown__risk-badge ${
              check.passed ? "phalanx-mq--tournament-grade" : "phalanx-mq--synthetic-warning"
            }`}
            title={check.details}
            data-testid={`risk-check-${check.name}`}
          >
            {check.passed ? "✓" : "✗"} {check.name}
          </span>
        ))}
      </div>
      {!filter.passed && (
        <div
          className="phalanx-score-breakdown__structural-warning"
          role="alert"
          data-testid="structural-filter-warning"
        >
          This methodology would be{" "}
          <strong>REJECTED</strong> in Tournament mode (structural-risk filter failed).
        </div>
      )}
    </div>
  );
}

// ─── Main panel ───────────────────────────────────────────────────────────────

export interface ScoreBreakdownPanelProps {
  runId: string;
}

export function ScoreBreakdownPanel({ runId }: ScoreBreakdownPanelProps) {
  const query = useScoreBreakdown(runId);

  if (query.isPending) {
    return <ScoreSkeleton />;
  }

  // null = scoring not yet complete
  if (query.data === null || query.data === undefined) {
    return <ScoreSkeleton />;
  }

  if (query.isError) {
    return (
      <div
        className="phalanx-score-breakdown phalanx-score-breakdown--error"
        role="alert"
        data-testid="score-breakdown-error"
      >
        Score unavailable: {query.error?.message}
      </div>
    );
  }

  const view = query.data;

  // Parse the breakdown_json blob.
  let breakdown: ScoreBreakdown | null = null;
  try {
    breakdown = JSON.parse(view.breakdown_json) as ScoreBreakdown;
  } catch {
    // breakdown stays null — we'll render what we can from the summary columns
  }

  // Build chart data.
  const chartData =
    breakdown
      ? COMPONENT_ORDER.map((key) => {
          const rawVal = breakdown!.metrics[key];
          const weight = breakdown!.weights[key];
          const contribution = rawVal !== null ? rawVal * weight : 0;
          return {
            name: COMPONENT_LABELS[key],
            contribution: Math.abs(contribution),
            isNegative: key === "tail_risk_penalty",
            rawValue: rawVal,
            weight,
          };
        })
      : [];

  const finalScore = view.final_score ?? (breakdown?.final_score ?? null);
  const isScore = view.is_score ?? (breakdown?.is_score ?? null);
  const structuralFilter = breakdown?.structural_filter ?? null;

  function fmtScore(n: number | null): string {
    if (n === null) return "—";
    return n.toFixed(3);
  }

  return (
    <div className="phalanx-score-breakdown" data-testid="score-breakdown-panel">
      {/* Score header */}
      <div className="phalanx-score-breakdown__header">
        <div className="phalanx-score-breakdown__final-score" data-testid="final-score">
          <span style={{ fontSize: "0.65rem", color: "#808080", textTransform: "uppercase", letterSpacing: "0.05em" }}>
            Final Score
          </span>
          <span
            style={{
              fontSize: "2rem",
              fontWeight: 700,
              color: GOLD,
              fontVariantNumeric: "tabular-nums",
            }}
          >
            {fmtScore(finalScore)}
          </span>
        </div>
        {isScore !== null && (
          <div className="phalanx-score-breakdown__is-score" data-testid="is-score">
            <span style={{ fontSize: "0.65rem", color: "#606060", textTransform: "uppercase", letterSpacing: "0.05em" }}>
              IS Score
            </span>
            <span style={{ fontSize: "1.1rem", color: "#a0a0a0", fontVariantNumeric: "tabular-nums" }}>
              {fmtScore(isScore)}
            </span>
          </div>
        )}
        <div style={{ fontSize: "0.65rem", color: "#505050" }}>
          Formula v{view.formula_version} · {view.mode} mode
        </div>
      </div>

      {/* Component bar chart */}
      {chartData.length > 0 && (
        <div className="phalanx-score-breakdown__chart" data-testid="score-chart">
          <h4 className="phalanx-score-breakdown__section-title">Component Contributions</h4>
          <ResponsiveContainer width="100%" height={220}>
            <BarChart
              layout="vertical"
              data={chartData}
              margin={{ top: 4, right: 16, bottom: 4, left: 110 }}
            >
              <CartesianGrid strokeDasharray="3 3" stroke="#222" horizontal={false} />
              <XAxis type="number" tick={{ fill: "#808080", fontSize: 11 }} />
              <YAxis
                type="category"
                dataKey="name"
                tick={{ fill: "#a0a0a0", fontSize: 11 }}
                width={105}
              />
              <Tooltip
                contentStyle={{ background: "#111", border: "1px solid #333", fontSize: "0.75rem" }}
                formatter={(value: number, _name: string, item: { payload?: { rawValue?: number | null; weight?: number } }) => {
                  const raw = item.payload?.rawValue ?? null;
                  const w = item.payload?.weight ?? 0;
                  return [
                    `${String(value).slice(0, 8)} (raw: ${raw !== null ? raw.toFixed(4) : "—"}, weight: ${w.toFixed(2)})`,
                    "Contribution",
                  ] as [string, string];
                }}
              />
              <Bar dataKey="contribution" radius={[0, 2, 2, 0]} name="Contribution">
                {chartData.map((entry, index) => (
                  <Cell
                    key={`cell-${index}`}
                    fill={entry.isNegative ? RED : GOLD}
                    fillOpacity={0.8}
                  />
                ))}
              </Bar>
            </BarChart>
          </ResponsiveContainer>
        </div>
      )}

      {/* Structural risk filter */}
      {structuralFilter && <RiskFilterSection filter={structuralFilter} />}
    </div>
  );
}

export default ScoreBreakdownPanel;
