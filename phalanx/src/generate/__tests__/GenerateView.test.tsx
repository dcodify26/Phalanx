/**
 * Plan 03-04 — GenerateView tests.
 *
 * Tests:
 *   (1) Renders two-pane layout with methodology select + trader-name + Monaco preview.
 *   (2) Preview auto-updates on form change — generate_preview called after form fill.
 *   (3) Clicking Generate opens ConfirmGenerateModal with correct data.
 *   (7) MainAppShell has 4 tabs with Generate — default tab is lab.
 *   (8) Lint-failed preview surfaces red banner — no modal opened.
 *
 * Note: tests (1), (3), (8) use real timers (waitFor uses setTimeout internally).
 * Test (2) uses real timers + actual 500ms debounce wait.
 */
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

// Mock bindings BEFORE imports that use them.
vi.mock("@/ipc/bindings", () => ({
  commands: {
    listMethodologies: vi.fn(),
    generatePreview: vi.fn(),
    generateConfirm: vi.fn(),
    generateCancel: vi.fn(),
    runMagicPreScan: vi.fn(),
  },
}));

import { commands } from "@/ipc/bindings";
import { GenerateView } from "../GenerateView";
import { MainAppShell } from "@/onboarding/MainAppShell";

const MOCK_METHODOLOGY = {
  schema_version: 1,
  id: "donchian-breakout-baseline",
  name: "Donchian Breakout Baseline",
  family: "donchian" as const,
  description: "Donchian channel breakout strategy.",
  symbols: ["XAUUSD"],
  timeframes: ["H1" as const],
  parameters: [
    {
      name: "channel_period",
      kind: "int" as const,
      default: "20",
      min: 5,
      max: 100,
      description: "Donchian channel lookback period",
    },
  ],
  template: "donchian-breakout-baseline.v1.tera",
  citations: [],
  risk_hints: null,
};

const MOCK_PREVIEW = {
  absolute_write_path: "C:\\MT4\\Experts\\EA_Alice_donchian-breakout-baseline.mq4",
  magic_number: 8000000,
  write_size_bytes: 4096,
  rendered_mql4: "// Phalanx EA mock content\n#property strict\n",
  fingerprint: "abc123",
};

function makeClient() {
  return new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 0 } },
  });
}

function renderView() {
  const client = makeClient();
  return {
    client,
    ...render(
      <QueryClientProvider client={client}>
        <GenerateView />
      </QueryClientProvider>,
    ),
  };
}

function renderShell() {
  const client = makeClient();
  return {
    client,
    ...render(
      <QueryClientProvider client={client}>
        <MainAppShell />
      </QueryClientProvider>,
    ),
  };
}

describe("GenerateView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    // Use real timers — waitFor depends on real setTimeout.
    vi.useRealTimers();

    vi.mocked(commands.listMethodologies).mockResolvedValue({
      status: "ok",
      data: [MOCK_METHODOLOGY],
    });

    vi.mocked(commands.generatePreview).mockResolvedValue({
      status: "ok",
      data: MOCK_PREVIEW,
    });

    vi.mocked(commands.generateConfirm).mockResolvedValue({
      status: "ok",
      data: "mock-ea-file-id",
    });

    vi.mocked(commands.generateCancel).mockResolvedValue({
      status: "ok",
      data: null,
    });
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  test(
    "(1) renders two-pane layout with methodology select and Monaco preview",
    async () => {
      renderView();

      // Wait for the two-pane layout and methodology select to load.
      await waitFor(() => {
        expect(screen.getByTestId("generate-two-pane")).toBeInTheDocument();
        expect(screen.getByTestId("methodology-select")).toBeInTheDocument();
      });

      // Left pane.
      expect(screen.getByTestId("generate-left-pane")).toBeInTheDocument();
      expect(screen.getByTestId("trader-name-input")).toBeInTheDocument();

      // Right pane with Monaco stub.
      expect(screen.getByTestId("generate-right-pane")).toBeInTheDocument();
      expect(screen.getByTestId("monaco-stub")).toBeInTheDocument();
    },
    10000,
  );

  test(
    "(2) preview auto-updates on form change — generate_preview called",
    async () => {
      // Uses real timers — debounce actually waits 500ms.
      vi.useRealTimers();
      const user = userEvent.setup();
      renderView();

      await waitFor(() => {
        expect(screen.getByTestId("methodology-select")).toBeInTheDocument();
      });

      // Select methodology.
      await user.selectOptions(
        screen.getByTestId("methodology-select"),
        "donchian-breakout-baseline",
      );

      // Enter trader name.
      await user.type(screen.getByTestId("trader-name-input"), "Alice");

      // Wait for the 500ms debounce + async resolve.
      await waitFor(
        () => {
          expect(commands.generatePreview).toHaveBeenCalled();
        },
        { timeout: 3000 },
      );

      expect(commands.generatePreview).toHaveBeenCalledWith(
        expect.any(String), // traderId
        "Alice",
        "donchian-breakout-baseline",
        expect.any(String), // JSON param values
      );
    },
    15000,
  );

  test(
    "(3) clicking Generate opens ConfirmGenerateModal with correct data",
    async () => {
      vi.useRealTimers();
      const user = userEvent.setup();
      renderView();

      await waitFor(() => {
        expect(screen.getByTestId("methodology-select")).toBeInTheDocument();
      });

      // Fill form.
      await user.selectOptions(
        screen.getByTestId("methodology-select"),
        "donchian-breakout-baseline",
      );
      await user.type(screen.getByTestId("trader-name-input"), "Alice");

      // Wait for preview to resolve (debounce + async).
      await waitFor(
        () => {
          const btn = screen.getByTestId("generate-btn");
          expect(btn).not.toBeDisabled();
        },
        { timeout: 3000 },
      );

      // Click Generate.
      await user.click(screen.getByTestId("generate-btn"));

      // Modal should open.
      await waitFor(() => {
        expect(screen.getByTestId("confirm-generate-modal")).toBeInTheDocument();
      });

      // Modal shows correct data.
      expect(screen.getByTestId("modal-write-path").textContent).toContain(
        "EA_Alice_donchian-breakout-baseline.mq4",
      );
      expect(screen.getByTestId("modal-magic-number").textContent).toBeTruthy();
      expect(screen.getByTestId("modal-write-size").textContent).toBeTruthy();
    },
    15000,
  );

  test(
    "(8) lint-failed preview surfaces red banner — no modal opens",
    async () => {
      vi.mocked(commands.generatePreview).mockResolvedValue({
        status: "error",
        error: "Generator: 2 finding(s) in rendered EA: [LOOK-01] Close[0] found",
      });

      vi.useRealTimers();
      const user = userEvent.setup();
      renderView();

      await waitFor(() => {
        expect(screen.getByTestId("methodology-select")).toBeInTheDocument();
      });

      await user.selectOptions(
        screen.getByTestId("methodology-select"),
        "donchian-breakout-baseline",
      );
      await user.type(screen.getByTestId("trader-name-input"), "Alice");

      await waitFor(
        () => {
          // Error banner shown (lint or general).
          const lintBanner = screen.queryByTestId("lint-error-banner");
          const errorBanner = screen.queryByTestId("preview-error-banner");
          expect(lintBanner || errorBanner).toBeTruthy();
        },
        { timeout: 3000 },
      );

      // No modal.
      expect(screen.queryByTestId("confirm-generate-modal")).toBeNull();
    },
    15000,
  );
});

describe("MainAppShell — 4 tabs", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.useRealTimers();

    vi.mocked(commands.listMethodologies).mockResolvedValue({
      status: "ok",
      data: [],
    });
  });

  test("(7) has 4 tabs with Generate; default tab is lab (not generate)", async () => {
    renderShell();

    // All 4 tabs exist.
    expect(screen.getByTestId("tab-lab")).toBeInTheDocument();
    expect(screen.getByTestId("tab-methodology")).toBeInTheDocument();
    expect(screen.getByTestId("tab-tournament")).toBeInTheDocument();
    expect(screen.getByTestId("tab-generate")).toBeInTheDocument();

    // Default selected tab is lab.
    const labTab = screen.getByTestId("tab-lab");
    expect(labTab).toHaveAttribute("aria-selected", "true");

    const generateTab = screen.getByTestId("tab-generate");
    expect(generateTab).toHaveAttribute("aria-selected", "false");
  });

  test(
    "(7b) clicking Generate tab switches to GenerateView",
    async () => {
      vi.mocked(commands.listMethodologies).mockResolvedValue({
        status: "ok",
        data: [],
      });

      const user = userEvent.setup();
      renderShell();

      const generateTab = screen.getByTestId("tab-generate");
      await user.click(generateTab);

      expect(generateTab).toHaveAttribute("aria-selected", "true");

      // GenerateView panel is shown.
      await waitFor(() => {
        const panel = screen.getByTestId("generate-panel");
        expect(panel).toBeInTheDocument();
      });
    },
    10000,
  );
});
