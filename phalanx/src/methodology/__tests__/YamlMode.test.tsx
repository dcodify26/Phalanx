/**
 * Plan 02-04 — YamlMode tests.
 *
 * Tests:
 *   (a) Renders the Monaco stub (mocked to a textarea) with the
 *       methodology's YAML text as its value.
 *   (b) Typing into the textarea triggers validateMethodologyText
 *       (debounced 500ms — vitest fake timers advance past the debounce).
 *   (c) Shows error banner when validation returns invalid.
 *
 * Monaco is mocked in test/setup.ts to a simple <textarea data-testid="monaco-stub">.
 * monaco-yaml is mocked in test/setup.ts via vi.mock.
 */
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor, act, fireEvent } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

vi.mock("@/ipc/bindings", () => ({
  commands: {
    validateMethodologyText: vi.fn(),
    saveMethodology: vi.fn(),
    listMethodologies: vi.fn(),
    getMethodology: vi.fn(),
  },
}));

import { commands } from "@/ipc/bindings";
import { YamlMode } from "../YamlMode";
import type { Methodology } from "../types";

const MOCK_METHODOLOGY: Methodology = {
  schema_version: 1,
  id: "test-method",
  name: "Test Method",
  family: "donchian",
  description: "A test methodology.",
  symbols: ["EURUSD"],
  timeframes: ["H1"],
  parameters: [],
  template: "test-method.v1.tera",
  citations: [{ title: "Test", url: "https://example.com" }],
  risk_hints: null,
};

const INITIAL_YAML = "schema_version: 1\nid: test-method\nname: Test Method\n";

function makeClient() {
  return new QueryClient({ defaultOptions: { queries: { retry: false } } });
}

describe("YamlMode", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  test("(a) renders Monaco stub with methodology's YAML text as value", () => {
    const client = makeClient();
    const onYamlChange = vi.fn();
    const onValidationChange = vi.fn();

    render(
      <QueryClientProvider client={client}>
        <YamlMode
          methodology={MOCK_METHODOLOGY}
          yamlText={INITIAL_YAML}
          onYamlChange={onYamlChange}
          onValidationChange={onValidationChange}
        />
      </QueryClientProvider>,
    );

    // The Monaco stub renders as a textarea (mocked in test/setup.ts)
    const editor = screen.getByTestId("monaco-stub");
    expect(editor).toBeInTheDocument();
    expect(editor).toHaveValue(INITIAL_YAML);
  });

  test("(b) typing triggers validateMethodologyText — debounce fires after 500ms", async () => {
    // Use real timers for this test (waitFor uses setTimeout internally)
    vi.useRealTimers();

    vi.mocked(commands.validateMethodologyText).mockResolvedValue({
      status: "ok",
      data: MOCK_METHODOLOGY,
    });

    const client = makeClient();
    const onYamlChange = vi.fn();
    const onValidationChange = vi.fn();

    render(
      <QueryClientProvider client={client}>
        <YamlMode
          methodology={MOCK_METHODOLOGY}
          yamlText={INITIAL_YAML}
          onYamlChange={onYamlChange}
          onValidationChange={onValidationChange}
        />
      </QueryClientProvider>,
    );

    const editor = screen.getByTestId("monaco-stub") as HTMLTextAreaElement;

    // Fire a change event. The debounce is 500ms; we wait for validation.
    act(() => {
      fireEvent.change(editor, { target: { value: "schema_version: 1\nid: test-method\n" } });
    });

    // Wait up to 2 seconds for the debounced call to fire.
    await waitFor(
      () => {
        expect(commands.validateMethodologyText).toHaveBeenCalled();
      },
      { timeout: 2000 },
    );
  });

  test("(c) shows error banner when validation returns invalid", async () => {
    vi.useRealTimers();

    vi.mocked(commands.validateMethodologyText).mockResolvedValue({
      status: "error",
      error: "at /name: minLength constraint violated",
    });

    const client = makeClient();
    const onYamlChange = vi.fn();
    const onValidationChange = vi.fn();

    render(
      <QueryClientProvider client={client}>
        <YamlMode
          methodology={MOCK_METHODOLOGY}
          yamlText="bad_yaml: true"
          onYamlChange={onYamlChange}
          onValidationChange={onValidationChange}
        />
      </QueryClientProvider>,
    );

    const editor = screen.getByTestId("monaco-stub") as HTMLTextAreaElement;

    act(() => {
      fireEvent.change(editor, { target: { value: "x:" } });
    });

    // Wait for debounce + render
    await waitFor(
      () => {
        expect(screen.getByTestId("yaml-validation-error")).toBeInTheDocument();
      },
      { timeout: 2000 },
    );
  });
});
