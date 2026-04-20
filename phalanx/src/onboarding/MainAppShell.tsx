/**
 * Plan 03-04 — MainAppShell with 4-tab navigation.
 *
 * Adds a 4th Generate tab to the existing Lab | Methodology | Tournament
 * tablist. Default tab stays "lab" — preserves Plan 01-04 + 02-04 behaviour.
 * StartTournamentButton stays in the footer bar (ONBOARD-04 chokepoint).
 *
 * GenerateView is lazy-loaded via React.lazy + Suspense to avoid paying
 * Monaco's ~900 KB bundle cost on every app start.
 *
 * Renders ONLY after `enter_main_app` resolves Ok — the OnboardingRouter
 * is the gate; this component never decides on its own whether the user
 * is allowed in.
 */
import { lazy, Suspense, useEffect, useState } from "react";
import { LabView } from "../lab/LabView";
import { MethodologyView } from "../methodology/MethodologyView";
import { TournamentView } from "../tournament/TournamentView";
import { StartTournamentButton } from "./TickDataWizardModal";

// Lazy-load GenerateView — Monaco is ~900 KB; defer until the tab is first clicked.
const GenerateView = lazy(() =>
  import("../generate/GenerateView").then((m) => ({ default: m.GenerateView }))
);

type Tab = "lab" | "methodology" | "tournament" | "generate";

const TAB_LABELS: Record<Tab, string> = {
  lab: "Lab",
  methodology: "Methodology",
  tournament: "Tournament",
  generate: "Generate",
};

export function MainAppShell() {
  const [activeTab, setActiveTab] = useState<Tab>("lab");

  useEffect(() => {
    // Smoke marker for the Playwright Phase 0 + Phase 1 smoke specs.
    document.documentElement.setAttribute("data-phalanx-shell", "ready");
  }, []);

  return (
    <main
      className="flex min-h-0 flex-1 flex-col"
      data-testid="main-app-shell"
    >
      {/* Top tab bar — Lab | Methodology | Tournament | Generate */}
      <nav
        className="flex items-center gap-0 border-b border-neutral-800 bg-neutral-950/70 px-3"
        role="tablist"
        aria-label="Main navigation"
        data-testid="main-tab-bar"
      >
        {(["lab", "methodology", "tournament", "generate"] as Tab[]).map((tab) => (
          <button
            key={tab}
            type="button"
            role="tab"
            aria-selected={activeTab === tab}
            aria-controls={`${tab}-panel`}
            className={[
              "px-4 py-2 text-sm font-medium transition-colors duration-150",
              activeTab === tab
                ? "border-b-2 border-[#c9a84a] text-[#c9a84a]"
                : "border-b-2 border-transparent text-neutral-400 hover:text-neutral-200",
            ].join(" ")}
            onClick={() => setActiveTab(tab)}
            data-testid={`tab-${tab}`}
          >
            {TAB_LABELS[tab]}
          </button>
        ))}
      </nav>

      {/* View area — only the active tab renders */}
      <div
        className="flex min-h-0 flex-1 flex-col overflow-auto"
        role="tabpanel"
        id={`${activeTab}-panel`}
        aria-label={TAB_LABELS[activeTab]}
        data-testid={`${activeTab}-panel`}
      >
        {activeTab === "lab" && <LabView />}
        {activeTab === "methodology" && <MethodologyView />}
        {activeTab === "tournament" && <TournamentView />}
        {activeTab === "generate" && (
          <Suspense fallback={<div className="generate-loading" style={{ padding: "1rem" }}>Loading generator…</div>}>
            <GenerateView />
          </Suspense>
        )}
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
