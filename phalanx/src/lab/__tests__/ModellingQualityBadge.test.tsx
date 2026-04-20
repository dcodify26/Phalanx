import { render, screen } from "@testing-library/react";
import { describe, expect, test } from "vitest";
import { ModellingQualityBadge } from "../ModellingQualityBadge";

describe("ModellingQualityBadge — three-state INGEST-10 badge", () => {
  test("pct >= floor renders tournament-grade (gold)", () => {
    render(<ModellingQualityBadge pct={99.9} floor={90} />);
    const badge = screen.getByTestId("modelling-quality-badge");
    expect(badge).toHaveAttribute("data-state", "tournament-grade");
    expect(badge.className).toMatch(/phalanx-mq--tournament-grade/);
    expect(badge.textContent).toMatch(/Tournament/);
    expect(badge.textContent).toMatch(/99\.90%/);
  });

  test("pct exactly equal to floor is tournament-grade", () => {
    render(<ModellingQualityBadge pct={90} floor={90} />);
    expect(screen.getByTestId("modelling-quality-badge")).toHaveAttribute(
      "data-state",
      "tournament-grade",
    );
  });

  test("25 <= pct < floor renders lab-only (amber)", () => {
    render(<ModellingQualityBadge pct={50} floor={90} />);
    const badge = screen.getByTestId("modelling-quality-badge");
    expect(badge).toHaveAttribute("data-state", "lab-only");
    expect(badge.className).toMatch(/phalanx-mq--lab-only/);
    expect(badge.textContent).toMatch(/Lab-only/);
    expect(badge.textContent).toMatch(/50\.00%/);
    expect(badge).toHaveAttribute("title", expect.stringContaining("90"));
  });

  test("pct just below floor is lab-only", () => {
    render(<ModellingQualityBadge pct={89.99} floor={90} />);
    expect(screen.getByTestId("modelling-quality-badge")).toHaveAttribute(
      "data-state",
      "lab-only",
    );
  });

  test("pct < 25 renders synthetic-warning (red) with synthetic-tick tooltip", () => {
    render(<ModellingQualityBadge pct={20} floor={90} />);
    const badge = screen.getByTestId("modelling-quality-badge");
    expect(badge).toHaveAttribute("data-state", "synthetic-warning");
    expect(badge.className).toMatch(/phalanx-mq--synthetic-warning/);
    expect(badge.textContent).toMatch(/Synthetic/);
    expect(badge.textContent).toMatch(/20\.00%/);
    expect(badge.getAttribute("title")).toMatch(/Synthetic ticks/);
    expect(badge.getAttribute("title")).toMatch(/backtest may be fiction/);
  });

  test("respects a non-default floor (Tournament floor lowered to 80)", () => {
    render(<ModellingQualityBadge pct={85} floor={80} />);
    expect(screen.getByTestId("modelling-quality-badge")).toHaveAttribute(
      "data-state",
      "tournament-grade",
    );
  });
});
