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
      default:
        throw new Error(`unmocked tauri command: ${cmd}`);
    }
  }),
}));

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
