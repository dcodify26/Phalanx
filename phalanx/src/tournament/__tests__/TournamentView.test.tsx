/**
 * Plan 02-04 — TournamentView tests.
 *
 * Tests:
 *   (a) Renders empty state when no seasons exist.
 *   (b) Renders season cards from mocked listSeasons; clicking one shows state machine.
 */
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, test, vi } from "vitest";

vi.mock("@/ipc/bindings", () => ({
  commands: {
    listSeasons: vi.fn(),
    getSeasonState: vi.fn(),
    createSeason: vi.fn(),
    advanceSeason: vi.fn(),
    listMethodologies: vi.fn(),
  },
}));

import { commands } from "@/ipc/bindings";
import { TournamentView } from "../TournamentView";

const MOCK_SEASON = {
  id: "season-1",
  name: "Demo Season 2026-04",
  current_phase: "submissions" as const,
  scoring_formula_version: 1,
  locked_symbols_json: '["XAUUSD","GBPJPY"]',
  created_at: "2026-04-20T00:00:00Z",
};

const MOCK_SEASON_STATE = {
  id: "season-1",
  name: "Demo Season 2026-04",
  current_phase: "submissions" as const,
  scoring_formula_version: 1,
  locked_symbols_json: '["XAUUSD","GBPJPY"]',
  is_window_start: "2026-04-20T00:00:00Z",
  is_window_end: "2027-04-20T00:00:00Z",
  oos_window_start: "2027-04-20T00:00:00Z",
  oos_window_end: "2027-07-20T00:00:00Z",
  wfo_train_months: 12,
  wfo_test_months: 3,
  wfo_step_months: 3,
  free_parameter_cap: 5,
  modelling_quality_floor_pct: 90.0,
  created_at: "2026-04-20T00:00:00Z",
  recent_transitions: [],
  recent_audit: [],
};

function makeClient() {
  return new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 0 } },
  });
}

function renderView() {
  const client = makeClient();
  return render(
    <QueryClientProvider client={client}>
      <TournamentView />
    </QueryClientProvider>,
  );
}

describe("TournamentView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  test("(a) renders empty state when no seasons exist", async () => {
    vi.mocked(commands.listSeasons).mockResolvedValue({ status: "ok", data: [] });

    renderView();

    await waitFor(() => {
      expect(screen.getByTestId("tournament-empty-state")).toBeInTheDocument();
    });

    // The "Create demo season" button should be visible.
    expect(screen.getByTestId("create-demo-season-btn")).toBeInTheDocument();
  });

  test("(b) renders season cards from listSeasons; clicking one shows state machine", async () => {
    vi.mocked(commands.listSeasons).mockResolvedValue({
      status: "ok",
      data: [MOCK_SEASON],
    });
    vi.mocked(commands.getSeasonState).mockResolvedValue({
      status: "ok",
      data: MOCK_SEASON_STATE,
    });

    renderView();

    // Wait for season card to render.
    await waitFor(() => {
      expect(screen.getByTestId("season-card")).toBeInTheDocument();
    });

    // Click the season card.
    const user = userEvent.setup();
    await user.click(screen.getByTestId("season-card"));

    // State machine should be visible.
    await waitFor(() => {
      expect(screen.getByTestId("season-state-machine")).toBeInTheDocument();
    });
  });
});
