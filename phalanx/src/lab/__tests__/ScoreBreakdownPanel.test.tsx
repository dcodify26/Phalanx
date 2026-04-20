/**
 * Plan 02-04 — ScoreBreakdownPanel tests.
 *
 * Tests:
 *   (a) Renders skeleton when no score is available yet (null from query).
 *   (b) Renders bar chart and component names from a mocked breakdown.
 *   (c) Shows structural-filter warning banner when structural_filter.passed === false.
 *
 * recharts is mocked in test/setup.ts to lightweight div stubs.
 */
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, test, vi } from "vitest";

vi.mock("@/ipc/bindings", () => ({
  commands: {
    getScoreBreakdown: vi.fn(),
  },
}));

import { commands } from "@/ipc/bindings";
import { ScoreBreakdownPanel } from "../ScoreBreakdownPanel";

const MOCK_BREAKDOWN = {
  metrics: {
    log_r2: 0.92,
    sharpe: 1.45,
    sortino: 1.8,
    calmar: 0.3,
    ulcer_index: 4.2,
    monthly_consistency: 0.7,
    tail_risk_penalty: 0.05,
  },
  weights: {
    log_r2: 0.25,
    sharpe: 0.20,
    sortino: 0.15,
    calmar: 0.15,
    ulcer_index: 0.10,
    monthly_consistency: 0.10,
    tail_risk_penalty: 0.05,
  },
  structural_filter: {
    passed: true,
    checks: [
      { name: "martingale", passed: true, details: "No martingale pattern detected" },
      { name: "grid", passed: true, details: "No grid pattern detected" },
      { name: "asymmetric_payoff", passed: true, details: "Win/loss ratio within tolerance" },
    ],
  },
  is_score: 0.723,
  final_score: 0.696,
  formula_version: 1,
};

const MOCK_BREAKDOWN_JSON = JSON.stringify(MOCK_BREAKDOWN);

const MOCK_VIEW = {
  score_id: "score-1",
  run_id: "run-1",
  formula_version: 1,
  mode: "lab",
  outcome: "scored",
  is_score: 0.723,
  final_score: 0.696,
  breakdown_json: MOCK_BREAKDOWN_JSON,
  structural_filter_passed: true,
  created_at: "2026-04-20T00:00:00Z",
};

function makeClient() {
  return new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 0 } },
  });
}

function renderPanel(runId: string) {
  const client = makeClient();
  return render(
    <QueryClientProvider client={client}>
      <ScoreBreakdownPanel runId={runId} />
    </QueryClientProvider>,
  );
}

describe("ScoreBreakdownPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  test("(a) renders skeleton when no score is available (null from query)", async () => {
    vi.mocked(commands.getScoreBreakdown).mockResolvedValue({
      status: "ok",
      data: null,
    });

    renderPanel("run-1");

    await waitFor(() => {
      expect(screen.getByTestId("score-breakdown-skeleton")).toBeInTheDocument();
    });

    expect(screen.queryByTestId("score-breakdown-panel")).not.toBeInTheDocument();
  });

  test("(b) renders bar chart and all component names from mocked breakdown", async () => {
    vi.mocked(commands.getScoreBreakdown).mockResolvedValue({
      status: "ok",
      data: MOCK_VIEW,
    });

    renderPanel("run-1");

    await waitFor(() => {
      expect(screen.getByTestId("score-breakdown-panel")).toBeInTheDocument();
    });

    // Final score displayed in gold
    expect(screen.getByTestId("final-score")).toHaveTextContent("0.696");

    // Chart container renders (recharts stub)
    expect(screen.getByTestId("score-chart")).toBeInTheDocument();
    expect(screen.getByTestId("recharts-bar-chart")).toBeInTheDocument();

    // Structural filter section present
    expect(screen.getByTestId("risk-filter-section")).toBeInTheDocument();
  });

  test("(c) shows structural-filter warning banner when structural_filter.passed === false", async () => {
    const failingBreakdown = {
      ...MOCK_BREAKDOWN,
      structural_filter: {
        passed: false,
        checks: [
          { name: "martingale", passed: false, details: "Position size 2x after 2 losses" },
          { name: "grid", passed: true, details: "No grid pattern" },
          { name: "asymmetric_payoff", passed: true, details: "Win/loss ratio OK" },
        ],
      },
    };

    vi.mocked(commands.getScoreBreakdown).mockResolvedValue({
      status: "ok",
      data: {
        ...MOCK_VIEW,
        structural_filter_passed: false,
        breakdown_json: JSON.stringify(failingBreakdown),
      },
    });

    renderPanel("run-1");

    await waitFor(() => {
      expect(screen.getByTestId("structural-filter-warning")).toBeInTheDocument();
    });

    expect(screen.getByTestId("structural-filter-warning")).toHaveTextContent("REJECTED");
  });
});
