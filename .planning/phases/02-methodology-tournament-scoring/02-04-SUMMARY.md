---
phase: "02"
plan: "04"
subsystem: "frontend-ui-composition"
tags: [methodology-editor, tournament-view, score-breakdown, leaderboard, navigation, monaco, recharts, tanstack-query]
dependency_graph:
  requires: ["02-01", "02-02", "02-03"]
  provides: ["methodology-ui", "tournament-ui", "score-breakdown-ui", "3-tab-shell"]
  affects: ["lab-view", "leaderboard", "report-detail", "main-app-shell"]
tech_stack:
  added:
    - "monaco-editor@0.52.2"
    - "monaco-yaml@5.4.1"
    - "@monaco-editor/react@4.7.0"
  patterns:
    - "TanStack Query per-row useQuery with dedup (ScoreCell)"
    - "Singleton Tauri event listener in LabView useEffect"
    - "monaco-yaml inline schema via Vite ?raw import (no network fetch)"
    - "Recharts BarChart vertical layout with Cell fill logic"
key_files:
  created:
    - "phalanx/src/methodology/types.ts"
    - "phalanx/src/methodology/monacoSetup.ts"
    - "phalanx/src/methodology/useMethodologies.ts"
    - "phalanx/src/methodology/useSaveMethodology.ts"
    - "phalanx/src/methodology/FormMode.tsx"
    - "phalanx/src/methodology/YamlMode.tsx"
    - "phalanx/src/methodology/MethodologyEditor.tsx"
    - "phalanx/src/methodology/MethodologyView.tsx"
    - "phalanx/src/styles/methodology.css"
    - "phalanx/src/tournament/types.ts"
    - "phalanx/src/tournament/useSeasons.ts"
    - "phalanx/src/tournament/useSeasonState.ts"
    - "phalanx/src/tournament/useAdvanceSeason.ts"
    - "phalanx/src/tournament/PhaseIndicator.tsx"
    - "phalanx/src/tournament/SeasonStateMachine.tsx"
    - "phalanx/src/tournament/GateDecisionsLog.tsx"
    - "phalanx/src/tournament/Top3SelectionPanel.tsx"
    - "phalanx/src/tournament/TournamentView.tsx"
    - "phalanx/src/styles/tournament.css"
    - "phalanx/src/lab/useScoreBreakdown.ts"
    - "phalanx/src/lab/ScoreBreakdownPanel.tsx"
    - "phalanx/src/lab/__tests__/ScoreBreakdownPanel.test.tsx"
    - "phalanx/src/onboarding/__tests__/MainAppShell.test.tsx"
  modified:
    - "phalanx/src/styles/app.css"
    - "phalanx/test/setup.ts"
    - "phalanx/vite.config.ts"
    - "phalanx/package.json"
    - "phalanx/src/lab/types.ts"
    - "phalanx/src/lab/LabView.tsx"
    - "phalanx/src/lab/ReportDetail.tsx"
    - "phalanx/src/lab/Leaderboard.tsx"
    - "phalanx/src/lab/__tests__/Leaderboard.test.tsx"
    - "phalanx/src/onboarding/MainAppShell.tsx"
decisions:
  - "Monaco YAML worker uses Vite worker.format:es to bundle yaml.worker correctly in Tauri webview"
  - "Inline _schema.v1.json via ?raw import avoids network fetch inside Tauri sandbox"
  - "Singleton phalanx://score-complete listener in LabView (not per-hook) avoids N event subscriptions for N leaderboard rows"
  - "breakdown_json parsed in ScoreBreakdownPanel — the TEXT blob from Rust contains the full per-component breakdown"
  - "Per-row useScoreBreakdown in ScoreCell accepted for v1 small N; TanStack Query deduplicates identical queryKeys"
  - "noUncheckedIndexedAccess required ! assertion on array accesses throughout test fixtures"
  - "JSX rejected in .ts test setup file — used React.createElement in vi.mock factories instead"
  - "Recharts Tooltip formatter item.payload typed as optional — fixed with payload? optional chaining"
metrics:
  duration: "~3 hours (session split across context boundary)"
  completed_date: "2026-04-20"
  tasks_completed: 3
  files_changed: 34
---

# Phase 02 Plan 04: Wave 3 UI Composition Summary

Wired all three Wave 1+2 backend systems (methodology registry, tournament engine, scoring crate) to dedicated React route views with Monaco YAML editing, event-driven score invalidation, and a 3-tab MainAppShell replacing the single-view Lab shell.

## Tasks Completed

| Task | Name | Commit | Key Files |
|------|------|--------|-----------|
| 1 | Methodology Editor route | 2e7654c | FormMode.tsx, YamlMode.tsx, MethodologyEditor.tsx, MethodologyView.tsx, monacoSetup.ts |
| 2 | Tournament view route | f7a8fe9 | TournamentView.tsx, SeasonStateMachine.tsx, PhaseIndicator.tsx, GateDecisionsLog.tsx |
| 3 | Score Breakdown + 3-tab nav | e55ac63 | ScoreBreakdownPanel.tsx, useScoreBreakdown.ts, MainAppShell.tsx (rewrite), Leaderboard.tsx |

## What Was Built

**Task 1 — Methodology Editor route**

Full YAML-first methodology editor with two modes:

- **Form mode**: in-house schema renderer (`FormMode.tsx`) that maps methodology YAML schema fields to typed inputs — string+enum renders as select, arrays of objects as repeating rows with add/remove. No `@rjsf/core` dependency needed.
- **YAML mode**: `@monaco-editor/react` wrapper with `monaco-yaml` configured with the inline frozen `_schema.v1.json` schema for autocomplete and validation. `monacoSetup.ts` provides an idempotent `setupMonacoYaml()` call that sets the YAML worker and schema only once.

Mode-switching is blocked when there are unsaved changes (`isDirty`). Save button requires `isYamlValid && isDirty` in YAML mode. `MethodologyView.tsx` renders a 2-column layout: sidebar card list + main editor area. Cards have full WCAG AA keyboard navigation (`role="button"`, `aria-selected`, Enter/Space handlers).

`vite.config.ts` required `worker: { format: "es" }` for correct YAML worker bundling in the Tauri webview.

**Task 2 — Tournament view route**

Event-sourced season state machine exposed through three query hooks (`useSeasons`, `useSeasonState`, `useAdvanceSeason`). `PhaseIndicator.tsx` renders 6 phase chips with `aria-current="step"` on the active phase. `SeasonStateMachine.tsx` drives the single Advance button using `validNextIntents(currentPhase)[0]` — the exhaustive switch in `tournament/types.ts` ensures every phase maps to exactly one next intent. `GateDecisionsLog.tsx` renders an audit table. `Top3SelectionPanel.tsx` is visible once `top3_selection` phase is reached.

**Task 3 — Score Breakdown panel + Lab leaderboard Score column + 3-tab navigation**

`ScoreBreakdownPanel.tsx` parses the `breakdown_json` TEXT blob from `ScoreBreakdownView` (the Rust side stores it as a raw JSON string), builds chart data from per-component metrics × weights, and renders a vertical Recharts `BarChart` with gold bars for metrics and red for `tail_risk_penalty`. Structural risk filter checks render as pass/fail badges; a warning banner appears when `structural_filter.passed === false`.

`LabView.tsx` registers a singleton `phalanx://score-complete` event listener that invalidates `['score-breakdown', runId]` and `['imported-reports']` queries — one listener regardless of how many leaderboard rows are visible.

`Leaderboard.tsx` gains a `ScoreCell` component per row that calls `useScoreBreakdown(runId)` and shows "…" while pending, "computing" while null (scoring in-flight), and the final score in gold (#c9a84a) when loaded.

`MainAppShell.tsx` was rewritten to add a `role="tablist"` navigation bar with Lab / Methodology / Tournament tabs. Default tab = "lab" preserves Plan 01-04 behavior. `StartTournamentButton` footer preserved (ONBOARD-04 chokepoint).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] JSX rejected in .ts test setup file**
- **Found during:** Task 1 (adding monaco mock to `test/setup.ts`)
- **Issue:** esbuild rejects `<textarea />` JSX in `.ts` files; setup.ts cannot be renamed to `.tsx` without changing the Vitest config
- **Fix:** Used `React.createElement("textarea", { "data-testid": "monaco-stub", ... })` inside the `vi.mock` factory, avoiding JSX entirely
- **Files modified:** `phalanx/test/setup.ts`
- **Commit:** 2e7654c

**2. [Rule 1 - Bug] monacoSetup.ts type skew with monaco-yaml**
- **Found during:** Task 1
- **Issue:** `configureMonacoYaml` from the installed `monaco-yaml@5.4.1` package has a different signature than the types shipped by the companion `monaco-types` peer — TypeScript rejected the direct call
- **Fix:** `(configureMonacoYaml as unknown as (opts: Record<string, unknown>) => void)(schema_opts)` — narrow cast that satisfies both the runtime call and the strict type checker
- **Files modified:** `phalanx/src/methodology/monacoSetup.ts`
- **Commit:** 2e7654c

**3. [Rule 1 - Bug] Recharts Tooltip formatter item.payload optional**
- **Found during:** Task 3
- **Issue:** Recharts types mark `item.payload` as optional (`Payload<number, string>`) but the local interface assumed it was required, causing a TypeScript error at `ScoreBreakdownPanel.tsx:279`
- **Fix:** Changed type annotation to `item: { payload?: { rawValue?: number | null; weight?: number } }` with optional chaining throughout
- **Files modified:** `phalanx/src/lab/ScoreBreakdownPanel.tsx`
- **Commit:** e55ac63

**4. [Rule 1 - Bug] Leaderboard tests broke when ScoreCell added useQuery**
- **Found during:** Task 3
- **Issue:** Existing Leaderboard tests rendered `<Leaderboard>` without a `QueryClientProvider`. Adding `ScoreCell` (which calls `useScoreBreakdown` → `useQuery`) caused all 5 tests to throw "No QueryClient set"
- **Fix:** Extracted `renderLeaderboard` helper that wraps in `QueryClientProvider` with `retry: false`
- **Files modified:** `phalanx/src/lab/__tests__/Leaderboard.test.tsx`
- **Commit:** e55ac63

**5. [Rule 2 - Missing] Fake timer conflict with waitFor in YamlMode debounce test**
- **Found during:** Task 1
- **Issue:** `vi.useFakeTimers()` intercepts `setTimeout` used by `waitFor`'s internal polling, causing the 1000ms default timeout to never fire
- **Fix:** Switched to real timers (`vi.useRealTimers()`) and used `waitFor({ timeout: 2000 })` to allow the 500ms debounce to fire naturally
- **Files modified:** `phalanx/src/methodology/__tests__/YamlMode.test.tsx`
- **Commit:** 2e7654c

## Self-Check: PASSED

| Item | Status |
|------|--------|
| phalanx/src/methodology/MethodologyView.tsx | FOUND |
| phalanx/src/tournament/TournamentView.tsx | FOUND |
| phalanx/src/lab/ScoreBreakdownPanel.tsx | FOUND |
| phalanx/src/lab/useScoreBreakdown.ts | FOUND |
| phalanx/src/onboarding/MainAppShell.tsx | FOUND |
| commit 2e7654c (task1) | FOUND |
| commit f7a8fe9 (task2) | FOUND |
| commit e55ac63 (task3) | FOUND |
| 61/61 vitest tests passing | PASSED |
| pnpm tsc --noEmit | CLEAN |
| pnpm vite build | CLEAN (894KB chunk / 263KB gzip expected for monaco-editor) |
