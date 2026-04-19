import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Titlebar } from "./Titlebar";

// Behaviour test for Plan 00-01 Task 2 (RESEARCH §7.4):
//   - The titlebar renders three window-control buttons.
//   - The brand area carries `data-tauri-drag-region` so Win11 honours
//     the drag region (NOT inherited by children — applied explicitly).
describe("Titlebar", () => {
  it("renders minimize, maximize, and close buttons", () => {
    render(<Titlebar />);
    expect(screen.getByRole("button", { name: /minimize/i })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /maximize/i })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /close/i })).toBeInTheDocument();
  });

  it("applies data-tauri-drag-region to the brand text", () => {
    const { container } = render(<Titlebar />);
    // At least one element with the attribute must contain the brand text.
    const dragRegions = container.querySelectorAll("[data-tauri-drag-region]");
    expect(dragRegions.length).toBeGreaterThanOrEqual(2);
    const hasBrandText = Array.from(dragRegions).some((el) =>
      (el.textContent ?? "").includes("Phalanx"),
    );
    expect(hasBrandText).toBe(true);
  });
});
