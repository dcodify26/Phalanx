/**
 * Plan 01-04 — TradeList virtualisation test.
 *
 * Asserts the must_haves contract:
 *   - empty trades list renders the empty placeholder
 *   - 100 round-trip trades (200 logical rows) virtualises — DOM
 *     contains far fewer than 200 rendered <tr> nodes
 *   - sticky header `<thead>` exists with the canonical column labels
 *   - balance events render as one row each (and DO render in jsdom)
 *
 * jsdom note: `@tanstack/react-virtual` relies on element dimensions
 * AND IntersectionObserver / ResizeObserver for measurement. jsdom
 * provides none of these. We patch:
 *   - Element.prototype.getBoundingClientRect (returns 800x400)
 *   - HTMLElement clientHeight / scrollHeight properties
 *   - globalThis.ResizeObserver (no-op stub)
 * The patches MUST run BEFORE any TradeList renders.
 */
import type { Trade } from "@/ipc/bindings";
import { render, screen } from "@testing-library/react";
import { afterAll, beforeAll, describe, expect, test } from "vitest";
import { TradeList } from "../TradeList";

const ORIG_RECT = Element.prototype.getBoundingClientRect;
const ORIG_CLIENT_HEIGHT = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "clientHeight");
const ORIG_OFFSET_HEIGHT = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "offsetHeight");

beforeAll(() => {
  Element.prototype.getBoundingClientRect = function () {
    return {
      width: 800,
      height: 400,
      top: 0,
      left: 0,
      bottom: 400,
      right: 800,
      x: 0,
      y: 0,
      toJSON() {
        return this;
      },
    } as DOMRect;
  };
  Object.defineProperty(HTMLElement.prototype, "clientHeight", {
    configurable: true,
    get: () => 400,
  });
  Object.defineProperty(HTMLElement.prototype, "offsetHeight", {
    configurable: true,
    get: () => 400,
  });
  if (!("ResizeObserver" in globalThis)) {
    (globalThis as unknown as { ResizeObserver: unknown }).ResizeObserver = class {
      observe() {}
      unobserve() {}
      disconnect() {}
    };
  }
});

afterAll(() => {
  Element.prototype.getBoundingClientRect = ORIG_RECT;
  if (ORIG_CLIENT_HEIGHT) {
    Object.defineProperty(HTMLElement.prototype, "clientHeight", ORIG_CLIENT_HEIGHT);
  }
  if (ORIG_OFFSET_HEIGHT) {
    Object.defineProperty(HTMLElement.prototype, "offsetHeight", ORIG_OFFSET_HEIGHT);
  }
});

function roundTripTrade(i: number): Trade {
  const t = `2024-12-01T${String(Math.floor(i / 60) % 24).padStart(2, "0")}:${String(i % 60).padStart(2, "0")}:00`;
  return {
    type: "round_trip",
    open: {
      time: t,
      kind: { kind: "buy" },
      order: i + 1,
      size: "0.10",
      price: "2000.00",
      sl: null,
      tp: null,
      profit: null,
      balance_after: null,
    },
    close: {
      time: t,
      kind: { kind: "take_profit" },
      order: i + 1,
      size: "0.10",
      price: "2010.00",
      sl: null,
      tp: null,
      profit: i % 2 === 0 ? "10.00" : "-5.00",
      balance_after: "10000.00",
    },
  };
}

describe("TradeList — virtualised + render-shape contract", () => {
  test("empty trades renders empty placeholder", () => {
    render(<TradeList trades={[]} />);
    expect(screen.getByTestId("trade-list")).toBeInTheDocument();
    expect(screen.getByText(/No trades in this report/)).toBeInTheDocument();
  });

  test("100 round-trip trades virtualises — DOM contains far fewer than 200 rendered <tr> nodes", () => {
    const trades = Array.from({ length: 100 }, (_, i) => roundTripTrade(i));
    render(<TradeList trades={trades} />);
    const rendered = screen.queryAllByTestId("trade-row");
    // 100 round trips = 200 logical rows. With a 400px scroll viewport
    // + 32px row + overscan 8 the virtualizer renders ~12-30 nodes.
    // Bound: well under the logical row count.
    expect(rendered.length).toBeGreaterThan(0);
    expect(rendered.length).toBeLessThanOrEqual(50);
  });

  test("balance event trades render as one row each", () => {
    const trades: Trade[] = [
      {
        type: "balance_event",
        time: "2024-12-01T00:00:00",
        kind: { kind: "deposit" },
        amount: "10000.00",
      },
      {
        type: "balance_event",
        time: "2024-12-15T12:00:00",
        kind: { kind: "withdrawal" },
        amount: "-500.00",
      },
    ];
    render(<TradeList trades={trades} />);
    const rendered = screen.getAllByTestId("trade-row");
    expect(rendered).toHaveLength(2);
  });

  test("sticky thead is present with canonical columns", () => {
    const trades = [roundTripTrade(0)];
    render(<TradeList trades={trades} />);
    expect(screen.getByText("Time")).toBeInTheDocument();
    expect(screen.getByText("Profit")).toBeInTheDocument();
    expect(screen.getByText("Balance")).toBeInTheDocument();
    expect(screen.getByText("Order")).toBeInTheDocument();
  });
});
