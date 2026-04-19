// Playwright config for the Phalanx desktop smoke test.
//
// Phase 0 ships ONE smoke test that asserts the app launches and renders
// the placeholder shell. Plan 00-05 extends this to assert the disclaimer
// modal renders (COMPL-01). The full suite (modal click-through, route
// guards, etc.) is built up in later plans.
//
// E2E runs against a Tauri-driver-driven Edge WebView2. The spec uses
// Playwright's standard `chromium` API but is configured to point at the
// `tauri-driver` port — locally and in CI. If `tauri-driver` isn't on PATH
// (developer didn't install it), the spec calls `test.skip()` so
// `pnpm test` doesn't break developer flow.
//
// Reference: 00-RESEARCH.md §6.5.

import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./test/e2e",
  // The Vitest `test/setup.ts` mocks Tauri APIs — Playwright must NOT
  // re-use that. Keep e2e isolated under test/e2e/ and excluded from
  // vitest.config.ts.
  fullyParallel: false,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  workers: 1,
  reporter: process.env.CI ? "github" : "list",
  timeout: 60_000,
  expect: { timeout: 10_000 },
  use: {
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
  },
  projects: [
    {
      name: "tauri-smoke",
      // Tauri-driver exposes a WebDriver endpoint; the spec connects via
      // chromium (Edge WebView2 is Chromium-based on Windows). The exact
      // wiring is finalised in the spec body so the workflow remains
      // declarative.
      testMatch: /.*\.smoke\.spec\.ts/,
    },
  ],
});
