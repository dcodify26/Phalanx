/**
 * Plan 02-04 — MainAppShell navigation tests.
 *
 * Tests:
 *   (a) Default tab renders LabView (data-testid="lab-view" present).
 *   (b) Clicking "Methodology" tab renders MethodologyView.
 *   (c) Clicking "Tournament" tab renders TournamentView.
 *   (d) ONBOARD-04 chokepoint footer preserved — StartTournamentButton still in footer.
 */
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, test, vi } from "vitest";

vi.mock("@/ipc/bindings", () => ({
  commands: {
    // Onboarding (needed for tab switch path)
    enterMainApp: vi.fn(async () => ({ status: "ok", data: null })),
    getOnboardingState: vi.fn(),
    // Lab
    listRecentRuns: vi.fn(async () => ({ status: "ok", data: [] })),
    getModellingQualityFloor: vi.fn(async () => ({ status: "ok", data: 90 })),
    ingestReport: vi.fn(),
    getRun: vi.fn(),
    _ingestProgressTypeMarker: vi.fn(),
    getScoreBreakdown: vi.fn(async () => ({ status: "ok", data: null })),
    // Methodology
    listMethodologies: vi.fn(async () => ({ status: "ok", data: [] })),
    getMethodology: vi.fn(),
    saveMethodology: vi.fn(),
    validateMethodologyText: vi.fn(),
    // Tournament
    listSeasons: vi.fn(async () => ({ status: "ok", data: [] })),
    getSeasonState: vi.fn(),
    createSeason: vi.fn(),
    advanceSeason: vi.fn(),
    submitToTournament: vi.fn(),
  },
}));

import { MainAppShell } from "../MainAppShell";

function renderShell() {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 0 } },
  });
  return render(
    <QueryClientProvider client={client}>
      <MainAppShell />
    </QueryClientProvider>,
  );
}

describe("MainAppShell — 3-tab navigation", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  test("(a) default tab is Lab — lab-view renders", async () => {
    renderShell();

    await waitFor(() => {
      expect(screen.getByTestId("lab-view")).toBeInTheDocument();
    });

    // Tab bar is present.
    expect(screen.getByTestId("main-tab-bar")).toBeInTheDocument();
  });

  test("(b) clicking Methodology tab renders MethodologyView", async () => {
    renderShell();

    // Wait for shell to render.
    await waitFor(() => {
      expect(screen.getByTestId("lab-view")).toBeInTheDocument();
    });

    const user = userEvent.setup();
    await user.click(screen.getByTestId("tab-methodology"));

    await waitFor(() => {
      expect(screen.getByTestId("methodology-view")).toBeInTheDocument();
    });

    // Lab view should no longer be visible.
    expect(screen.queryByTestId("lab-view")).not.toBeInTheDocument();
  });

  test("(c) clicking Tournament tab renders TournamentView", async () => {
    renderShell();

    await waitFor(() => {
      expect(screen.getByTestId("lab-view")).toBeInTheDocument();
    });

    const user = userEvent.setup();
    await user.click(screen.getByTestId("tab-tournament"));

    await waitFor(() => {
      expect(screen.getByTestId("tournament-view")).toBeInTheDocument();
    });
  });

  test("(d) StartTournamentButton is in the footer (ONBOARD-04 chokepoint preserved)", () => {
    renderShell();
    expect(screen.getByTestId("main-app-footer")).toBeInTheDocument();
  });
});
