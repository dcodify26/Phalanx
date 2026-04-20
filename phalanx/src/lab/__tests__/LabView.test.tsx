/**
 * Plan 01-04 — LabView wiring test.
 *
 * Renders LabView with mocked typed-IPC bindings. Asserts:
 *   - Empty leaderboard renders the empty-state when listRecentRuns returns [].
 *   - DropZone renders.
 *   - With a single mocked row + the row clicked + getRun returning a
 *     BacktestRunDetail, the ReportDetail mounts and shows the broker /
 *     symbol header + the equity-curve chart container.
 */
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

vi.mock("@/ipc/bindings", () => {
  return {
    commands: {
      ingestReport: vi.fn(async () => ({
        status: "ok",
        data: { outcome: "stored", id: "row-1", kind: "single" },
      })),
      listRecentRuns: vi.fn(async () => ({ status: "ok", data: [] })),
      getRun: vi.fn(async () => ({ status: "ok", data: null })),
      getModellingQualityFloor: vi.fn(async () => ({ status: "ok", data: 90 })),
    },
  };
});

vi.mock("lightweight-charts", () => {
  // Stub lightweight-charts so EquityCurveChart's createChart doesn't
  // try to mount canvas on jsdom (no canvas support there).
  const remove = vi.fn();
  const setData = vi.fn();
  const fitContent = vi.fn();
  return {
    ColorType: { Solid: "solid" },
    LineSeries: "LineSeries",
    createChart: vi.fn(() => ({
      addSeries: vi.fn(() => ({ setData })),
      timeScale: vi.fn(() => ({ fitContent })),
      remove,
    })),
  };
});

import { commands } from "@/ipc/bindings";
import { LabView } from "../LabView";

function renderLab() {
  const qc = new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 0 } },
  });
  return render(
    <QueryClientProvider client={qc}>
      <LabView />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
});

afterEach(() => {
  vi.clearAllMocks();
});

describe("LabView — Phase 1 Lab surface end-to-end wiring", () => {
  test("empty leaderboard renders the empty-state pitch + DropZone full mode", async () => {
    vi.mocked(commands.listRecentRuns).mockResolvedValue({ status: "ok", data: [] });
    renderLab();
    expect(await screen.findByTestId("lab-view")).toBeInTheDocument();
    expect(screen.getByTestId("drop-zone")).toBeInTheDocument();
    await waitFor(() => {
      expect(screen.getByTestId("leaderboard-empty")).toBeInTheDocument();
    });
  });

  test("non-empty leaderboard renders rows; clicking a row + detail loads renders ReportDetail", async () => {
    vi.mocked(commands.listRecentRuns).mockResolvedValue({
      status: "ok",
      data: [
        {
          id: "row-1",
          source_path: "C:/sample.htm",
          broker_label: "IC Markets-Demo",
          symbol: "XAUUSD",
          period_label: "H1 2024-12",
          modelling_quality_pct: 99.9,
          total_net_profit: "1234.56",
          total_trades: 200,
          maximal_drawdown_pct: 5.4,
          created_at: "2026-04-19T22:00:00.000Z",
        },
      ],
    });
    vi.mocked(commands.getRun).mockResolvedValue({
      status: "ok",
      data: {
        summary: {
          id: "row-1",
          source_path: "C:/sample.htm",
          broker_label: "IC Markets-Demo",
          symbol: "XAUUSD",
          period_label: "H1 2024-12",
          modelling_quality_pct: 99.9,
          total_net_profit: "1234.56",
          total_trades: 200,
          maximal_drawdown_pct: 5.4,
          created_at: "2026-04-19T22:00:00.000Z",
        },
        locale: "dot",
        mt4_build: 1380,
        encoding: "UTF-8",
        period_start: "2024-12-01T00:00:00",
        period_end: "2024-12-31T23:59:59",
        initial_deposit: "10000.00",
        gross_profit: "2500.00",
        gross_loss: "-1265.44",
        profit_factor: "1.97",
        expected_payoff: "6.17",
        absolute_drawdown: "0.00",
        maximal_drawdown_abs: "540.00",
        relative_drawdown_pct: 5.4,
        relative_drawdown_abs: "540.00",
        sharpe_ratio: "1.42",
        spread_label: "Current (5)",
        trades: [],
        equity_points: [
          { time: "2024-12-01T00:00:00", balance: "10000.00", kind: "initial" },
          { time: "2024-12-31T23:59:59", balance: "11234.56", kind: "post_trade" },
        ],
      } as never,
    });

    renderLab();
    const row = await screen.findByTestId("leaderboard-row");
    expect(row).toHaveAttribute("data-row-id", "row-1");

    await userEvent.click(row);

    await waitFor(() => {
      expect(screen.getByTestId("report-detail")).toBeInTheDocument();
    });
    expect(screen.getByTestId("report-summary-card")).toBeInTheDocument();
    expect(screen.getByTestId("equity-curve-chart")).toBeInTheDocument();
    // The broker label appears both in the leaderboard row + in the
    // detail header.
    expect(screen.getAllByText(/IC Markets-Demo/i).length).toBeGreaterThanOrEqual(2);
  });
});
