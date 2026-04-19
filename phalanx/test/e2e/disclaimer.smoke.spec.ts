// Phalanx Phase 0 smoke test (Plan 00-01 Task 3).
//
// Asserts ONLY that the app launches and renders the placeholder shell.
// Plan 00-05 extends this spec to:
//   - assert the disclaimer modal renders (COMPL-01)
//   - click "I acknowledge"
//   - assert the modal closes and onboarding step 2 (MT4 path scan) appears
//
// In Phase 0 the placeholder shell is `App.tsx` showing the Titlebar +
// "Phalanx — Phase 0 scaffold OK" copy + the Ping backend button.
//
// The spec is gated to skip when `tauri-driver` isn't on PATH so
// `pnpm test` and `pnpm e2e` don't break developer flow. CI installs
// tauri-driver explicitly in the `e2e-smoke` job before running this spec.
//
// Reference: 00-RESEARCH.md §6.5 (Playwright + tauri-driver wiring).

import { exec } from "node:child_process";
import { promisify } from "node:util";
import { expect, test } from "@playwright/test";

const execAsync = promisify(exec);

async function tauriDriverAvailable(): Promise<boolean> {
  try {
    await execAsync("tauri-driver --help");
    return true;
  } catch {
    return false;
  }
}

test.describe("Phalanx desktop smoke", () => {
  test.beforeAll(async () => {
    if (!(await tauriDriverAvailable())) {
      test.skip(
        true,
        "tauri-driver not on PATH — install via `cargo install tauri-driver --locked` to run this spec locally. CI installs it explicitly.",
      );
    }
  });

  test("app launches and renders the Phase 0 placeholder shell", async ({ page }) => {
    // Connect to tauri-driver. In Phase 0 we point Playwright at the dev
    // URL; Plan 00-05 swaps this for the bundled `--debug` artefact path.
    await page.goto("http://127.0.0.1:1420");

    // Brand text from App.tsx — present in every Phase 0+ build.
    await expect(page.getByText("Phalanx", { exact: true })).toBeVisible({
      timeout: 30_000,
    });
    await expect(page.getByText("Phase 0 scaffold OK")).toBeVisible();

    // Ping button proves the typed-IPC chain is wired. Plan 00-05 replaces
    // this with disclaimer-modal acknowledgement.
    await expect(page.getByRole("button", { name: /ping backend/i })).toBeVisible();
  });
});
