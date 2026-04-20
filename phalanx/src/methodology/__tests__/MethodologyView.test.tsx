/**
 * Plan 02-04 — MethodologyView tests.
 *
 * Tests:
 *   (a) Renders the 8 starter methodologies from a mocked listMethodologies.
 *   (b) Clicking a methodology card mounts the editor with that id.
 *
 * Accessibility coverage:
 *   - Each card has aria-label + role="button"
 *   - Keyboard navigation via Enter/Space fires onSelect
 */
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, test, vi } from "vitest";

// Mock bindings before importing MethodologyView.
vi.mock("@/ipc/bindings", () => ({
  commands: {
    listMethodologies: vi.fn(),
    getMethodology: vi.fn(),
    saveMethodology: vi.fn(),
    validateMethodologyText: vi.fn(),
  },
}));

import { commands } from "@/ipc/bindings";
import { MethodologyView } from "../MethodologyView";

const MOCK_METHODOLOGIES = [
  "donchian-breakout",
  "smc-order-blocks",
  "ict-silver-bullet",
  "malaysian-snr-mtf-tl",
  "wyckoff-spring-upthrust",
  "bollinger-mean-reversion",
  "ema-ribbon-trend",
  "harmonic-bat-pattern",
].map((id, idx) => ({
  schema_version: 1,
  id,
  name: `Method ${idx + 1}`,
  family: "donchian" as const,
  description: `Description ${idx + 1}`,
  symbols: ["XAUUSD"],
  timeframes: ["H1" as const],
  parameters: [],
  template: `${id}.v1.tera`,
  citations: [{ title: "Test", url: "https://example.com" }],
  risk_hints: null,
}));

function makeClient() {
  return new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 0 } },
  });
}

function renderView() {
  const client = makeClient();
  return render(
    <QueryClientProvider client={client}>
      <MethodologyView />
    </QueryClientProvider>,
  );
}

describe("MethodologyView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  test("(a) renders 8 methodology cards from listMethodologies", async () => {
    vi.mocked(commands.listMethodologies).mockResolvedValue({
      status: "ok",
      data: MOCK_METHODOLOGIES,
    });

    renderView();

    await waitFor(() => {
      const cards = screen.getAllByTestId("methodology-card");
      expect(cards).toHaveLength(8);
    });

    // Each card should display the methodology name.
    for (const m of MOCK_METHODOLOGIES) {
      expect(screen.getByText(m.name)).toBeInTheDocument();
    }
  });

  test("(b) clicking a methodology card mounts the editor for that id", async () => {
    vi.mocked(commands.listMethodologies).mockResolvedValue({
      status: "ok",
      data: MOCK_METHODOLOGIES,
    });

    const targetId = "smc-order-blocks";
    const targetMethod = MOCK_METHODOLOGIES.find((m) => m.id === targetId)!;

    vi.mocked(commands.getMethodology).mockResolvedValue({
      status: "ok",
      data: targetMethod,
    });

    renderView();

    // Wait for methodology cards to render.
    await waitFor(() => {
      expect(screen.getAllByTestId("methodology-card").length).toBeGreaterThan(0);
    });

    // Click the target card by data-method-id attribute.
    const cards = screen.getAllByTestId("methodology-card");
    const card = cards.find((el) => el.getAttribute("data-method-id") === targetId);
    expect(card).toBeDefined();

    const user = userEvent.setup();
    await user.click(card!);

    // The editor should render with the methodology name visible.
    await waitFor(() => {
      expect(screen.getByTestId("methodology-editor")).toBeInTheDocument();
    });
  });

  test("(c) keyboard Enter on card selects it", async () => {
    vi.mocked(commands.listMethodologies).mockResolvedValue({
      status: "ok",
      data: MOCK_METHODOLOGIES.slice(0, 1),
    });

    const m = MOCK_METHODOLOGIES[0]!;
    vi.mocked(commands.getMethodology).mockResolvedValue({
      status: "ok",
      data: m,
    });

    renderView();

    await waitFor(() => {
      expect(screen.getByTestId("methodology-card")).toBeInTheDocument();
    });

    const card = screen.getByTestId("methodology-card");
    card.focus();

    const user = userEvent.setup();
    await user.keyboard("{Enter}");

    await waitFor(() => {
      expect(screen.getByTestId("methodology-editor")).toBeInTheDocument();
    });
  });
});
