/**
 * Plan 01-04 — Leaderboard tests.
 * Plan 02-04 — wrapped in QueryClientProvider because ScoreCell now uses useQuery.
 */
import type { BacktestRunSummary } from "@/ipc/bindings";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, test, vi } from "vitest";
import { Leaderboard } from "../Leaderboard";
import { ModellingQualityBadge } from "../ModellingQualityBadge";

function makeRow(overrides: Partial<BacktestRunSummary> = {}): BacktestRunSummary {
  return {
    id: "row-1",
    source_path: "C:/fixtures/sample.htm",
    broker_label: "IC Markets-Demo",
    symbol: "XAUUSD",
    period_label: "H1 2024-12-01 .. 2024-12-31",
    modelling_quality_pct: 99.9,
    total_net_profit: "1234.56",
    total_trades: 42,
    maximal_drawdown_pct: 5.4,
    created_at: "2026-04-19T22:00:00.000Z",
    ...overrides,
  };
}

function makeClient() {
  return new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 0 } },
  });
}

function renderLeaderboard(
  props: Omit<React.ComponentProps<typeof Leaderboard>, "BadgeComponent">,
) {
  const client = makeClient();
  return render(
    <QueryClientProvider client={client}>
      <Leaderboard {...props} BadgeComponent={ModellingQualityBadge} />
    </QueryClientProvider>,
  );
}

describe("Leaderboard — single-row-per-report table", () => {
  test("empty array renders the empty-state pitch", () => {
    renderLeaderboard({ rows: [], floor: 90, selectedId: null, onSelect: () => {} });
    expect(screen.getByTestId("leaderboard-empty")).toHaveTextContent(
      /No reports imported yet/,
    );
  });

  test("renders one row per BacktestRunSummary with a ModellingQualityBadge per row", () => {
    const rows = [
      makeRow({ id: "r1", broker_label: "IC Markets-Demo", modelling_quality_pct: 99 }),
      makeRow({ id: "r2", broker_label: "Pepperstone-Demo", modelling_quality_pct: 50 }),
      makeRow({ id: "r3", broker_label: "Exness-Demo", modelling_quality_pct: 15 }),
    ];
    renderLeaderboard({ rows, floor: 90, selectedId: null, onSelect: () => {} });
    const renderedRows = screen.getAllByTestId("leaderboard-row");
    expect(renderedRows).toHaveLength(3);
    const badges = screen.getAllByTestId("modelling-quality-badge");
    expect(badges).toHaveLength(3);
    expect(badges[0]!).toHaveAttribute("data-state", "tournament-grade");
    expect(badges[1]!).toHaveAttribute("data-state", "lab-only");
    expect(badges[2]!).toHaveAttribute("data-state", "synthetic-warning");
  });

  test("clicking a row calls onSelect with that row's id", async () => {
    const onSelect = vi.fn();
    const rows = [
      makeRow({ id: "row-a" }),
      makeRow({ id: "row-b" }),
      makeRow({ id: "row-c" }),
    ];
    renderLeaderboard({ rows, floor: 90, selectedId: null, onSelect });
    const renderedRows = screen.getAllByTestId("leaderboard-row");
    await userEvent.click(renderedRows[1]!);
    expect(onSelect).toHaveBeenCalledWith("row-b");
  });

  test("selected row has data-selected=true", () => {
    const rows = [makeRow({ id: "row-a" }), makeRow({ id: "row-b" })];
    renderLeaderboard({ rows, floor: 90, selectedId: "row-b", onSelect: () => {} });
    const renderedRows = screen.getAllByTestId("leaderboard-row");
    expect(renderedRows[0]!).toHaveAttribute("data-selected", "false");
    expect(renderedRows[1]!).toHaveAttribute("data-selected", "true");
  });

  test("renders the broker / symbol / trades / max DD columns", () => {
    const rows = [makeRow()];
    renderLeaderboard({ rows, floor: 90, selectedId: null, onSelect: () => {} });
    expect(screen.getByText("IC Markets-Demo")).toBeInTheDocument();
    expect(screen.getByText("XAUUSD")).toBeInTheDocument();
    expect(screen.getByText("42")).toBeInTheDocument();
    expect(screen.getByText(/5\.40%/)).toBeInTheDocument();
  });
});
