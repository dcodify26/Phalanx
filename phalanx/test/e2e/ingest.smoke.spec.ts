// Plan 01-04 — Phase 1 ingest smoke spec.
//
// Per CONTEXT decision (Plan 01-04 Task 2 action I): Tauri Playwright
// e2e is brittle for drag-drop because the Tauri webview's OS-level
// drag-drop event isn't reachable from Playwright (the dialog plugin
// exposes paths via Rust, not the DOM). Two strategies:
//
//   1. Drive the file picker via the Open Report button + use a
//      Playwright fixture that injects the picked path through a
//      pre-test command-line setup of the dialog mock.
//   2. Vitest fallback: assert the equivalent flow at the JS layer
//      (LabView.test.tsx already exercises listRecentRuns + getRun +
//      ReportDetail render with a mocked typed-IPC bindings).
//
// Phase 1 ships strategy 2. This spec is documented + skipped so
// Phase 4's Tournament UX work can revisit drag-drop e2e once the
// tauri-driver harness has matured. Keeping the file lets CI pick it
// up the moment the gate is lifted.
//
// The vitest equivalents that satisfy the must_haves contract:
//   - LabView.test.tsx — round-trip from list -> select row -> detail
//     panel renders with summary + equity chart.
//   - DropZone.test.tsx — onDragDropEvent + file-picker entry points.
//   - Leaderboard.test.tsx — row click dispatches onSelect.
//   - TradeList.test.tsx — virtualisation bounds DOM nodes.
//   - ModellingQualityBadge.test.tsx — three-state INGEST-10 badge.
//
// Reference: 01-04-PLAN.md Task 2 action I + the autopilot CI runner
// brittleness note in defensive_execution.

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

test.describe("Phalanx Lab ingest smoke (Phase 1)", () => {
  test.beforeAll(async () => {
    if (!(await tauriDriverAvailable())) {
      test.skip(
        true,
        "tauri-driver not on PATH — install via `cargo install tauri-driver --locked` to run this spec locally. CI installs it explicitly.",
      );
    }
    // Even with tauri-driver, drag-drop e2e is brittle on the autopilot
    // CI runner because the Tauri webview's OS-level drop event isn't
    // exposed through Playwright. Vitest LabView.test.tsx covers the
    // equivalent flow at the JS layer. Lift this skip once the harness
    // matures (Phase 4 Tournament UX work owns that).
    test.skip(true, "Tauri+Playwright drag-drop brittle on CI; vitest LabView.test.tsx covers the equivalent flow.");
  });

  test("drop bundled IC Markets fixture -> see leaderboard row -> click -> see detail", async ({
    page,
  }) => {
    await page.goto("http://127.0.0.1:1420");
    // Walk past the onboarding chokepoint (assumes a pre-completed
    // test profile; Phase 4 e2e harness will provide a deterministic
    // way to seed the disclaimer + demo broker columns).
    await expect(page.getByTestId("lab-view")).toBeVisible({ timeout: 30_000 });
    await expect(page.getByTestId("drop-zone")).toBeVisible();

    // The Open Report button drives the @tauri-apps/plugin-dialog
    // open() picker. CI test harness needs to mock the dialog to
    // return the bundled fixture path. Phase 4 will land the harness;
    // this test is currently skipped.
    await page.getByTestId("drop-zone-pick").click();

    // Within 5s a leaderboard row appears with the IC Markets-Demo
    // broker label.
    await expect(page.getByTestId("leaderboard-row")).toBeVisible({ timeout: 5_000 });
    await expect(page.getByText(/IC Markets-Demo/i)).toBeVisible();

    // Click the row -> the report-detail mounts.
    await page.getByTestId("leaderboard-row").first().click();
    await expect(page.getByTestId("report-detail")).toBeVisible({ timeout: 5_000 });
    await expect(page.getByTestId("equity-curve-chart")).toBeVisible();
  });
});
