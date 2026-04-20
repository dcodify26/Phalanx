/**
 * Plan 05 — placeholder MainAppShell.
 *
 * Phase 0 placeholder Lab area. Renders ONLY after `enter_main_app`
 * resolves Ok — the OnboardingRouter is the gate; this component
 * never decides on its own whether the user is allowed in.
 *
 * Future: Phase 4 swaps this for the full Lab UI (leaderboard,
 * trader-detail, equity curves, etc.).
 */
import { useEffect, useState } from "react";
import { StartTournamentButton } from "./TickDataWizardModal";

export function MainAppShell() {
  // Phase 0 telemetry: how many sample backtest rows do we have?
  // Reads via the typed-IPC layer is overkill for one count, so we
  // surface a placeholder string. Phase 1 INGEST will replace with
  // a real query.
  const [enteredAt] = useState(() => new Date().toLocaleTimeString());
  useEffect(() => {
    // Smoke marker for the Playwright Phase 0 smoke spec.
    document.documentElement.setAttribute("data-phalanx-shell", "ready");
  }, []);
  return (
    <main
      className="flex flex-1 flex-col items-center justify-center gap-6 p-12 text-center"
      data-testid="main-app-shell"
    >
      <h1 className="font-display text-4xl text-[color:var(--color-phalanx-gold)] italic tracking-wide">
        Welcome to Phalanx
      </h1>
      <p className="max-w-xl text-neutral-400 text-sm leading-relaxed">
        Phase 0 placeholder Lab. The bundled sample backtest is now in your store. Phase 1 INGEST
        will surface real parsed metrics here; Phase 4 will replace this with the full Lab UI.
      </p>
      <p className="text-neutral-500 text-xs">Entered at {enteredAt}</p>
      <StartTournamentButton />
    </main>
  );
}
