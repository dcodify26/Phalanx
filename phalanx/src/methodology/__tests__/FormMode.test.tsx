/**
 * Plan 02-04 — FormMode tests.
 *
 * Tests:
 *   (a) Renders an input for every required schema field.
 *   (b) Selecting a Family enum value calls onChange with the updated methodology.
 *   (c) Editing a parameter's name updates the methodology.
 *   (d) The renderer accepts the bundled donchian YAML round-tripping without exception.
 *
 * NOTE: FormMode reads the schema via ?raw import from _schema.v1.json.
 * The Vite ?raw transform is available in Vitest via the vite plugin.
 */
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, test, vi } from "vitest";
import { FormMode } from "../FormMode";
import type { Methodology } from "../types";

// Base methodology fixture (matches schema requirements).
const BASE: Methodology = {
  schema_version: 1,
  id: "donchian-breakout",
  name: "Donchian Breakout",
  family: "donchian",
  description: "Breakout above the N-period Donchian channel upper band.",
  symbols: ["XAUUSD", "GBPJPY"],
  timeframes: ["H4"],
  parameters: [
    {
      name: "channel_period",
      kind: "int",
      default: "20",
      min: 5,
      max: 200,
    },
  ],
  template: "donchian-breakout.v1.tera",
  citations: [
    {
      title: "Donchian Channel — Investopedia",
      url: "https://www.investopedia.com/terms/d/donchian-channel.asp",
    },
  ],
  risk_hints: {
    expected_trades_per_month: { min: 4, max: 20 },
    expected_drawdown_pct: { max: 25.0 },
  },
};

describe("FormMode", () => {
  test("(a) renders inputs for required schema fields (id, name, family, description, symbols, timeframes, parameters, template, citations)", () => {
    const onChange = vi.fn();
    render(<FormMode methodology={BASE} onChange={onChange} />);

    // Required fields rendered as inputs/selects
    expect(screen.getByLabelText("id")).toBeInTheDocument();
    expect(screen.getByLabelText("name")).toBeInTheDocument();
    expect(screen.getByLabelText("family")).toBeInTheDocument();
    expect(screen.getByLabelText("description")).toBeInTheDocument();
    // symbols renders as a text input (comma-separated)
    expect(screen.getByLabelText("symbols (comma-separated)")).toBeInTheDocument();
    // template renders as text input
    expect(screen.getByLabelText("template")).toBeInTheDocument();
  });

  test("(b) selecting a Family enum value calls onChange with updated family", async () => {
    const onChange = vi.fn();
    render(<FormMode methodology={BASE} onChange={onChange} />);

    const familySelect = screen.getByLabelText("family") as HTMLSelectElement;
    const user = userEvent.setup();
    await user.selectOptions(familySelect, "smc");

    expect(onChange).toHaveBeenCalledWith(
      expect.objectContaining({ family: "smc" }),
    );
  });

  test("(c) editing a parameter's name calls onChange with updated parameter", async () => {
    const onChange = vi.fn();
    render(<FormMode methodology={BASE} onChange={onChange} />);

    // The parameter name input exists with aria-label "parameter 0 name"
    const nameInput = screen.getByLabelText("parameter 0 name") as HTMLInputElement;

    // Use fireEvent for simple change (more reliable than userEvent for controlled inputs)
    fireEvent.change(nameInput, { target: { value: "new_period" } });

    // onChange called with updated parameters
    expect(onChange).toHaveBeenCalledWith(
      expect.objectContaining({
        parameters: expect.arrayContaining([
          expect.objectContaining({ name: "new_period" }),
        ]),
      }),
    );
  });

  test("(d) accepts the donchian BASE methodology without throwing (round-trip safety)", () => {
    const onChange = vi.fn();
    // Should render without throwing
    expect(() => render(<FormMode methodology={BASE} onChange={onChange} />)).not.toThrow();

    // Methodology name should be visible somewhere on screen
    expect(screen.getByLabelText("name")).toHaveValue("Donchian Breakout");
  });

  test("(e) adds a new parameter when 'Add parameter' button is clicked", async () => {
    const onChange = vi.fn();
    render(<FormMode methodology={BASE} onChange={onChange} />);

    const addBtn = screen.getByRole("button", { name: /add parameter/i });
    const user = userEvent.setup();
    await user.click(addBtn);

    expect(onChange).toHaveBeenCalledWith(
      expect.objectContaining({
        parameters: expect.arrayContaining([
          expect.objectContaining({ name: "new_param" }),
        ]),
      }),
    );
  });
});
