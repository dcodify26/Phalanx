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

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(async () => null),
}));
