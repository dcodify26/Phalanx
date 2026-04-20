/**
 * Plan 01-04 — MainAppShell now renders the Phase 1 Lab view.
 *
 * Replaces Plan 00-05's "Welcome to Phalanx" placeholder with the real
 * Lab view (drop zone + leaderboard + report detail). The
 * StartTournamentButton placeholder from Plan 00-05 stays — Phase 4
 * will wire the real Tournament action through the wizard-completed
 * gate (ONBOARD-04 enforcement).
 *
 * Renders ONLY after `enter_main_app` resolves Ok — the OnboardingRouter
 * is the gate; this component never decides on its own whether the user
 * is allowed in.
 */
import { useEffect } from "react";
import { LabView } from "../lab/LabView";
import { StartTournamentButton } from "./TickDataWizardModal";

export function MainAppShell() {
  useEffect(() => {
    // Smoke marker for the Playwright Phase 0 + Phase 1 smoke specs.
    document.documentElement.setAttribute("data-phalanx-shell", "ready");
  }, []);
  return (
    <main
      className="flex min-h-0 flex-1 flex-col"
      data-testid="main-app-shell"
    >
      <div className="flex min-h-0 flex-1 flex-col overflow-auto">
        <LabView />
      </div>
      <footer
        className="flex items-center justify-end gap-3 border-neutral-800 border-t bg-neutral-950/70 px-5 py-2"
        data-testid="main-app-footer"
      >
        <StartTournamentButton />
      </footer>
    </main>
  );
}
