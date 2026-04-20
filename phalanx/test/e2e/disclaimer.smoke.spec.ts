// Phalanx Phase 0 smoke test (Plan 00-01 Task 3, extended by Plan 00-05 Task 2).
//
// Phase 0 must prove:
//   1. The app launches and the disclaimer modal renders (COMPL-01).
//   2. Clicking "I acknowledge" advances to the MT4 path wizard
//      (the first transition in the strict server-authoritative wizard).
//
// The full multi-step E2E (MT4 confirm → demo broker → sample fixture →
// MainAppShell) lives in Phase 1+; Phase 0 only needs to prove the
// first transition works.
//
// Skipped when `tauri-driver` isn't on PATH so `pnpm test` and `pnpm e2e`
// don't break developer flow. CI installs tauri-driver explicitly in
// the `e2e-smoke` job before running this spec.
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

  test("disclaimer renders on first run and acknowledge advances to MT4 step", async ({ page }) => {
    // Connect to tauri-driver. In Phase 0 we point Playwright at the dev
    // URL; later phases swap this for the bundled `--debug` artefact path.
    await page.goto("http://127.0.0.1:1420");

    // Disclaimer modal renders (COMPL-01).
    await expect(page.getByTestId("disclaimer-gate")).toBeVisible({ timeout: 30_000 });
    // Load-bearing "demo accounts only" clause from the resources/disclaimer/v1.md
    // file (Plan 04 pinned this in a unit test).
    await expect(page.getByText(/demo accounts only/i)).toBeVisible();

    // Scroll the body to the bottom so the acknowledge button enables.
    const body = page.getByTestId("disclaimer-body");
    await body.evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    const ack = page.getByTestId("disclaimer-acknowledge");
    await expect(ack).toBeEnabled();

    // Click acknowledge → backend writes ack + advances state machine.
    await ack.click();

    // MT4 path wizard renders next (step 2 of the strict wizard).
    await expect(page.getByTestId("mt4-path-wizard")).toBeVisible({ timeout: 5_000 });
    await expect(page.getByText(/MetaTrader 4/i)).toBeVisible();
  });
});
