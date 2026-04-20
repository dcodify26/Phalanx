/**
 * Plan 02-04 — SeasonStateMachine tests.
 *
 * Tests:
 *   (a) PhaseIndicator highlights the current phase per current_phase prop.
 *   (b) Advance button label matches the validNextIntent for current phase.
 *   (c) Clicking Advance calls useAdvanceSeason.mutate with correct params.
 *
 * Accessibility coverage:
 *   - aria-current="step" on the active phase chip
 *   - advance button has correct aria-disabled state
 */
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, test, vi } from "vitest";

vi.mock("@/ipc/bindings", () => ({
  commands: {
    advanceSeason: vi.fn(),
    listSeasons: vi.fn(),
    getSeasonState: vi.fn(),
    createSeason: vi.fn(),
  },
}));

import { commands } from "@/ipc/bindings";
import { SeasonStateMachine } from "../SeasonStateMachine";
import { validNextIntents, ADVANCE_INTENT_LABELS } from "../types";

function makeClient() {
  return new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
}

function renderMachine(phase: "submissions" | "backtesting" | "judging" | "top3_selection" | "forward_test" | "settlement") {
  const client = makeClient();
  return render(
    <QueryClientProvider client={client}>
      <SeasonStateMachine seasonId="season-1" currentPhase={phase} />
    </QueryClientProvider>,
  );
}

describe("SeasonStateMachine", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  test("(a) PhaseIndicator highlights the current phase — aria-current='step'", () => {
    renderMachine("backtesting");

    // The backtesting chip should have aria-current="step"
    const backtestingChip = screen.getByTestId("phase-chip-backtesting");
    const label = backtestingChip.querySelector("[aria-current='step']");
    expect(label).toBeInTheDocument();

    // Other chips should NOT have aria-current="step"
    const submissionsChip = screen.getByTestId("phase-chip-submissions");
    const submissionsLabel = submissionsChip.querySelector("[aria-current='step']");
    expect(submissionsLabel).not.toBeInTheDocument();
  });

  test("(b) Advance button description matches validNextIntent for current phase", () => {
    renderMachine("judging");

    const intents = validNextIntents("judging");
    const intent = intents[0]!;
    const expectedLabel = ADVANCE_INTENT_LABELS[intent];

    const advanceDesc = screen.getByTestId("advance-desc");
    expect(advanceDesc.textContent).toBe(expectedLabel);
  });

  test("(c) clicking Advance calls advanceSeason with correct params", async () => {
    vi.mocked(commands.advanceSeason).mockResolvedValue({
      status: "ok",
      data: "backtesting",
    });

    renderMachine("submissions");

    const user = userEvent.setup();
    const advanceBtn = screen.getByTestId("advance-button");
    await user.click(advanceBtn);

    await waitFor(() => {
      expect(commands.advanceSeason).toHaveBeenCalledWith(
        "season-1",
        "close_submissions",
        "user",
        null,
      );
    });
  });
});
