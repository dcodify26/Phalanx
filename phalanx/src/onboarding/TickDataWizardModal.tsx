/**
 * Plan 05 — TickDataWizardModal (ONBOARD-04 stub).
 *
 * Phase 0 ships ONLY the wizard scaffolding — single read-only screen
 * explaining Tickstory + Dukascopy with external links + an "I'll set
 * this up later" button. The full wizard (download links, fixture
 * import, bar-by-bar progress) is Phase 5.
 *
 * **NOT shown during onboarding.** Triggered by the first click of any
 * Tournament-mode action via the placeholder `<StartTournamentButton />`
 * in `MainAppShell`. Lab mode is fully usable without this modal —
 * RESEARCH §4.6 + CONTEXT.md decision.
 *
 * The Tournament-mode enforcement gate (non-skippable for Tournament)
 * lands in Phase 4 when the real Tournament UI ships.
 */
import { useState } from "react";

export function TickDataWizardModal({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  if (!open) return null;
  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-sm"
      data-testid="tickdata-wizard-modal"
    >
      <div className="flex w-full max-w-xl flex-col rounded-lg border border-[color:var(--color-phalanx-gold)]/30 bg-neutral-950 p-6 shadow-2xl">
        <h2 className="mb-3 font-display text-xl text-[color:var(--color-phalanx-gold)] italic">
          Tournament tick data setup
        </h2>
        <p className="mb-4 text-neutral-300 text-sm leading-relaxed">
          Tournament mode runs against high-fidelity tick data so the modelling quality stays at
          99%+. Lab mode works with whatever tick quality your MT4 install already has, but
          Tournament is stricter.
        </p>
        <p className="mb-4 text-neutral-300 text-sm leading-relaxed">
          Recommended source: <strong>Tickstory</strong> (free tier covers EURUSD, GBPUSD, XAUUSD)
          backed by Dukascopy historical ticks.
        </p>
        <ul className="mb-5 list-disc pl-5 text-neutral-400 text-xs leading-relaxed">
          <li>
            <a
              className="text-[color:var(--color-phalanx-gold)] underline hover:opacity-80"
              href="https://tickstory.com"
              target="_blank"
              rel="noreferrer"
            >
              tickstory.com
            </a>{" "}
            — install + import .fxt files into MT4
          </li>
          <li>
            <a
              className="text-[color:var(--color-phalanx-gold)] underline hover:opacity-80"
              href="https://www.dukascopy.com/swiss/english/marketwatch/historical/"
              target="_blank"
              rel="noreferrer"
            >
              Dukascopy historical data
            </a>{" "}
            — the upstream tick source
          </li>
        </ul>
        <p className="mb-5 text-neutral-500 text-xs italic">
          Phase 5 will ship the full guided wizard: download links, fixture import, bar-by-bar
          progress, and the Tournament-mode enforcement gate. Phase 0 is informational only.
        </p>
        <div className="flex justify-end gap-2">
          <button
            type="button"
            onClick={onClose}
            className="rounded border border-neutral-700 px-4 py-2 text-neutral-300 text-sm transition-colors hover:bg-neutral-800"
            data-testid="tickdata-wizard-later"
          >
            I'll set this up later
          </button>
        </div>
      </div>
    </div>
  );
}

/**
 * Placeholder Tournament action button. Phase 0 has no real Tournament
 * logic; clicking this fires the Tickstory modal and otherwise does
 * nothing. Phase 4 swaps the no-op for the real Tournament-start
 * action wired through the wizard-completed check.
 */
export function StartTournamentButton() {
  // Hook into local state since Phase 0 has no real Tournament action.
  // Phase 4 will replace with the real start-tournament mutation.
  const [open, setOpen] = useState(false);
  return (
    <>
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="rounded border border-[color:var(--color-phalanx-gold)]/40 px-4 py-2 text-[color:var(--color-phalanx-gold)] text-sm transition-colors hover:bg-[color:var(--color-phalanx-gold)]/10"
        data-testid="start-tournament-button"
      >
        Start a Tournament run
      </button>
      <TickDataWizardModal open={open} onClose={() => setOpen(false)} />
    </>
  );
}
