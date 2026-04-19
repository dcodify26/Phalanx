// Vitest setup. Runs before every test file.
//
// Mocks `@tauri-apps/api/core`'s `invoke` so component tests can render
// IPC-using components without a Tauri host. Each command is routed by
// name; `ping` returns "pong" to match the Rust implementation.
//
// Mocks `@tauri-apps/api/window` so titlebar buttons (minimize/maximize/
// close) are no-ops in tests.
import "@testing-library/jest-dom/vitest";
import { vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string, _args?: Record<string, unknown>) => {
    switch (cmd) {
      case "ping":
        return "pong";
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
