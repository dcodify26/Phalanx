// Vitest setup. Runs before every test file.
//
// Mocks `@tauri-apps/api/core`'s `invoke` so component tests can render
// IPC-using components without a Tauri host. Each command is routed by
// name; defaults match the Rust implementations so simple tests don't
// need their own `vi.mock`. Tests that need to assert error paths
// override individual commands via `vi.spyOn(commands, '...')` or by
// remocking `@/ipc/bindings` directly (see router.test.tsx).
//
// Mocks `@tauri-apps/api/window` so titlebar buttons (minimize/maximize/
// close) are no-ops in tests.
//
// Mocks `@tauri-apps/api/webview` so the Lab DropZone's drag-drop
// listener is a no-op in jsdom.
//
// Mocks `@tauri-apps/api/event` so ProgressIndicator's listen() doesn't
// throw in jsdom.
//
// Mocks `@tauri-apps/plugin-dialog` so Mt4PathWizard's manual file
// picker doesn't try to open a real OS dialog.
import "@testing-library/jest-dom/vitest";
import { vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string, _args?: Record<string, unknown>) => {
    switch (cmd) {
      case "ping":
        return "pong";
      case "get_disclaimer_text":
        return "This is a test disclaimer. Not financial advice. Demo accounts only.";
      case "get_disclaimer_version":
        return 1;
      case "get_onboarding_state":
        return {
          step: "disclaimer",
          disclaimerAcknowledged: false,
          demoBrokerDesignated: false,
          mt4PathsConfirmed: false,
          sampleFixtureImported: false,
          tickdataConfigured: false,
        };
      case "scan_mt4_installs":
        return [];
      case "acknowledge_disclaimer":
      case "confirm_mt4_paths":
      case "confirm_demo_broker":
      case "import_sample_fixture":
      case "enter_main_app":
        return null;
      // Plan 01-04 ingest commands — defaults so simple tests don't
      // need to remock; tests that assert specific shapes override.
      case "ingest_report":
        return { outcome: "stored", id: "mock-ingest-id", kind: "single" };
      case "list_recent_runs":
        return [];
      case "get_run":
        return null;
      case "get_modelling_quality_floor":
        return 90;
      case "_ingest_progress_type_marker":
        return null;
      // Plan 02-01 methodology commands — defaults for simple tests.
      case "list_methodologies":
        return [];
      case "get_methodology":
        return null;
      case "save_methodology":
        return null;
      case "validate_methodology_text":
        return null;
      // Plan 02-02 scoring commands.
      case "get_score_breakdown":
        return null;
      case "_score_complete_type_marker":
        return null;
      // Plan 02-03 tournament commands.
      case "create_season":
        return "mock-season-id";
      case "list_seasons":
        return [];
      case "get_season_state":
        return null;
      case "advance_season":
        return "submissions";
      case "submit_to_tournament":
        return { outcome: "rejected", rejections: [] };
      // Plan 03-04 generate commands.
      case "generate_preview":
        return {
          absolute_write_path: "C:\\MT4\\Experts\\EA_Alice_donchian-breakout-baseline.mq4",
          magic_number: 8000000,
          write_size_bytes: 4096,
          rendered_mql4: "// Phalanx EA preview",
          fingerprint: "abc123",
        };
      case "generate_confirm":
        return "mock-ea-file-id";
      case "generate_cancel":
        return null;
      case "run_magic_pre_scan":
        return {
          files_scanned: 0,
          files_skipped_too_large: 0,
          files_skipped_malformed: 0,
          files_skipped_timeout: 0,
          magics_found: [],
          magics_reserved: 0,
        };
      default:
        throw new Error(`unmocked tauri command: ${cmd}`);
    }
  }),
}));

// Mock @monaco-editor/react to a simple textarea stub so YamlMode tests
// don't need a real Monaco instance in jsdom.
// Uses createElement to avoid JSX in a .ts file.
vi.mock("@monaco-editor/react", () => {
  const React = require("react");
  return {
    default: ({
      value,
      onChange,
    }: {
      value?: string;
      onChange?: (v: string | undefined) => void;
    }) =>
      React.createElement("textarea", {
        value: value ?? "",
        onChange: (e: { target: { value: string } }) => onChange?.(e.target.value),
        "data-testid": "monaco-stub",
      }),
  };
});

// Mock monaco-yaml so setupMonacoYaml() doesn't try to load workers.
vi.mock("monaco-yaml", () => ({
  configureMonacoYaml: vi.fn(),
}));

// Mock recharts to lightweight stubs — the full library triggers canvas
// calls that fail in jsdom. Uses createElement to avoid JSX in a .ts file.
vi.mock("recharts", () => {
  const React = require("react");
  return {
    BarChart: ({ children }: { children?: unknown }) =>
      React.createElement("div", { "data-testid": "recharts-bar-chart" }, children),
    Bar: ({ dataKey, name }: { dataKey?: string; name?: string }) =>
      React.createElement("div", { "data-testid": `recharts-bar-${dataKey ?? name ?? "bar"}` }),
    XAxis: () => React.createElement("div", { "data-testid": "recharts-x-axis" }),
    YAxis: () => React.createElement("div", { "data-testid": "recharts-y-axis" }),
    Tooltip: () => React.createElement("div", { "data-testid": "recharts-tooltip" }),
    CartesianGrid: () => React.createElement("div", { "data-testid": "recharts-grid" }),
    ResponsiveContainer: ({ children }: { children?: unknown }) =>
      React.createElement("div", { "data-testid": "recharts-responsive-container" }, children),
    Cell: () => React.createElement("div", { "data-testid": "recharts-cell" }),
  };
});

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: vi.fn(async () => {}),
    toggleMaximize: vi.fn(async () => {}),
    close: vi.fn(async () => {}),
  }),
}));

vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({
    onDragDropEvent: vi.fn(async (_handler: (event: unknown) => void) => {
      // Return a no-op unlisten.
      return () => {};
    }),
  }),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async (_event: string, _handler: (event: unknown) => void) => {
    // Return a no-op unlisten.
    return () => {};
  }),
  emit: vi.fn(async () => {}),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(async () => null),
}));
