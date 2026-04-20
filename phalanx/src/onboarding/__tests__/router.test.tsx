/**
 * Plan 05 — server-authoritative chokepoint test.
 *
 * Asserts the must_haves contract: `<MainAppShell />` MUST NOT render
 * until `commands.enterMainApp()` resolves Ok, even if the frontend's
 * cached onboarding state appears `complete`. This is the gate proof —
 * a frontend hack (broken backend, replayed mock data, cached state
 * surviving a reset) cannot bypass the disclaimer + demo-broker
 * server-side requirements.
 *
 * Two assertions:
 *   1. enter_main_app rejected → MainAppShell does NOT render; the
 *      router falls back to the disclaimer screen.
 *   2. enter_main_app resolves Ok → MainAppShell renders.
 */
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

// Mock the typed bindings BEFORE importing the router so the router's
// `import { commands } from "@/ipc/bindings"` picks up the stub.
vi.mock("@/ipc/bindings", () => {
  return {
    commands: {
      ping: vi.fn(async () => ({ status: "ok", data: "pong" })),
      getOnboardingState: vi.fn(),
      acknowledgeDisclaimer: vi.fn(async () => ({ status: "ok", data: null })),
      scanMt4Installs: vi.fn(async () => ({ status: "ok", data: [] })),
      confirmMt4Paths: vi.fn(async () => ({ status: "ok", data: null })),
      confirmDemoBroker: vi.fn(async () => ({ status: "ok", data: null })),
      importSampleFixture: vi.fn(async () => ({ status: "ok", data: null })),
      enterMainApp: vi.fn(),
      getDisclaimerText: vi.fn(async () => ({
        status: "ok",
        data: "Test disclaimer body. Not financial advice. Demo accounts only.",
      })),
      getDisclaimerVersion: vi.fn(async () => ({ status: "ok", data: 1 })),
      inspectMt4Path: vi.fn(),
    },
  };
});

import { commands } from "@/ipc/bindings";
import { OnboardingRouter } from "../OnboardingRouter";

function renderRouter() {
  // Fresh QueryClient per test so cached state from one test doesn't
  // leak into the next.
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 0 } },
  });
  return render(
    <QueryClientProvider client={queryClient}>
      <OnboardingRouter />
    </QueryClientProvider>,
  );
}

describe("OnboardingRouter — server-authoritative enter_main_app gate", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });
  afterEach(() => {
    vi.clearAllMocks();
  });

  test("MainAppShell does NOT render until enter_main_app resolves Ok — defense in depth", async () => {
    // Onboarding state APPEARS complete on the frontend...
    vi.mocked(commands.getOnboardingState).mockResolvedValue({
      status: "ok",
      data: {
        step: "complete",
        disclaimerAcknowledged: true,
        demoBrokerDesignated: true,
        mt4PathsConfirmed: true,
        sampleFixtureImported: true,
        tickdataConfigured: false,
      },
    });
    // ...but the backend chokepoint refuses (e.g., disclaimer column
    // is actually NULL — the user hacked their state somehow).
    vi.mocked(commands.enterMainApp).mockResolvedValue({
      status: "error",
      error: "Onboarding incomplete: disclaimer",
    });

    renderRouter();

    // Assertion 1 — MainAppShell content MUST NOT appear.
    await waitFor(
      () => {
        expect(commands.enterMainApp).toHaveBeenCalled();
      },
      { timeout: 2000 },
    );
    // Defensive read: check at the moment after enterMainApp resolved
    // that no main-shell content is in the DOM.
    expect(screen.queryByTestId("main-app-shell")).not.toBeInTheDocument();
    expect(screen.queryByTestId("lab-view")).not.toBeInTheDocument();

    // Assertion 2 — Router falls back to the disclaimer screen.
    await waitFor(
      () => {
        expect(screen.getByTestId("disclaimer-gate")).toBeInTheDocument();
      },
      { timeout: 2000 },
    );
  });

  test("MainAppShell renders only after enter_main_app resolves Ok", async () => {
    vi.mocked(commands.getOnboardingState).mockResolvedValue({
      status: "ok",
      data: {
        step: "complete",
        disclaimerAcknowledged: true,
        demoBrokerDesignated: true,
        mt4PathsConfirmed: true,
        sampleFixtureImported: true,
        tickdataConfigured: false,
      },
    });
    // Backend chokepoint accepts.
    vi.mocked(commands.enterMainApp).mockResolvedValue({
      status: "ok",
      data: null,
    });

    renderRouter();

    await waitFor(
      () => {
        expect(screen.getByTestId("main-app-shell")).toBeInTheDocument();
      },
      { timeout: 2000 },
    );
    // Plan 01-04 — MainAppShell now renders the real Lab view in place
    // of the Plan 00-05 "Welcome to Phalanx" placeholder. Assert the
    // lab-view test id is present.
    expect(screen.getByTestId("lab-view")).toBeInTheDocument();
  });

  test("router routes to the disclaimer step when state.step === disclaimer", async () => {
    vi.mocked(commands.getOnboardingState).mockResolvedValue({
      status: "ok",
      data: {
        step: "disclaimer",
        disclaimerAcknowledged: false,
        demoBrokerDesignated: false,
        mt4PathsConfirmed: false,
        sampleFixtureImported: false,
        tickdataConfigured: false,
      },
    });

    renderRouter();

    await waitFor(
      () => {
        expect(screen.getByTestId("disclaimer-gate")).toBeInTheDocument();
      },
      { timeout: 2000 },
    );
    // enterMainApp must NOT have been called — we never reached the
    // CompleteGate code path.
    expect(commands.enterMainApp).not.toHaveBeenCalled();
  });
});
