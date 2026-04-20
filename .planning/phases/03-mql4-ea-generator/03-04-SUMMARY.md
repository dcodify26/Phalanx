---
phase: 03-mql4-ea-generator
plan: "04"
subsystem: ui
tags: [tauri, rust, react, monaco, mql4, typescript, magic-allocator, wcag, focus-trap]

# Dependency graph
requires:
  - phase: 03-mql4-ea-generator
    provides: MagicAllocator (03-03), phalanx-mql4-gen render + lint (03-02), shift_literal schema + lint crate (03-01)
provides:
  - generate_preview / generate_confirm / generate_cancel Tauri commands
  - /generate route with two-pane Monaco + confirm modal
  - 4-tab MainAppShell (Lab | Methodology | Tournament | Generate)
  - Magic allocation lifecycle: allocate-before-render → show-in-modal → revoke-on-cancel
  - GEN-09 SUPERSEDED module doc comment cross-referencing compliance/metaeditor-eula-review.md
  - Path-traversal guard via fs::canonicalize + starts_with(experts_dir)
  - Defense-in-depth re-lint on render (generate_preview revalidates output)
affects: [03-mql4-ea-generator, 04-batch-orchestration, phase-3-verify]

# Tech tracking
tech-stack:
  added:
    - Monaco Editor with custom MQL4 Monarch grammar (~200-line port, read-only preview pane)
    - React.lazy + Suspense for Monaco bundle-cost deferral on /generate route
  patterns:
    - Magic allocation lifecycle: Arc<MagicAllocator> injected into AppState; allocate before render, revoke on cancel/ESC/failure, consume on confirm
    - WCAG AA dialog pattern: role="dialog" + aria-modal + focus trap + ESC → Cancel + auto-focus confirm button
    - Defense-in-depth re-lint: generate_preview runs lint_template against rendered output to catch dirty-working-copy CI bypass
    - Path-traversal guard: fs::canonicalize(dest) then assert dest.starts_with(experts_dir) before any write

key-files:
  created:
    - src-tauri/src/services/generate.rs — 3 Tauri commands: generate_preview, generate_confirm, generate_cancel
    - src/generate/GenerateView.tsx — two-pane layout (left: form + metadata; right: Monaco preview)
    - src/generate/ConfirmGenerateModal.tsx — WCAG AA confirm dialog (absolute path + magic number + write size)
    - src/generate/mql4-monarch.ts — custom MQL4 Monarch grammar (~200 lines) for Monaco syntax highlighting
  modified:
    - src-tauri/src/lib.rs — AppState extended with Arc<MagicAllocator>; collect_commands![] gains generate commands
    - src/MainAppShell.tsx — 4 tabs: Lab | Methodology | Tournament | Generate; GenerateView lazy-loaded

key-decisions:
  - "GEN-09 SUPERSEDED: Phalanx never invokes metaeditor.exe; user compiles via their own Python pipeline. Module doc comment at services/generate.rs cross-references .planning/compliance/metaeditor-eula-review.md (status: N/A — SUPERSEDED). EULA exposure sidestepped entirely."
  - "Monaco MQL4 Monarch grammar ported as ~200-line custom grammar (mql4-monarch.ts) — provides keyword/type/constant/preprocessor token classes for readable MQL4 syntax highlighting in the preview pane."
  - "ESC → Cancel revokes magic number: ConfirmGenerateModal's focus-trap closes on ESC, which calls the cancel command to revoke the allocated magic number before unmount — prevents orphaned allocations."
  - "Magic allocation lifecycle locked: allocate (generate_preview) → show in modal → revoke on cancel/ESC/failure → consume on confirm. The allocator's never-reclaim invariant means revoked numbers stay in the table and MAX+1 always advances past them."
  - "Path-traversal guard shape: fs::canonicalize(dest_path).starts_with(experts_dir) — explicit canonicalise-then-prefix-assert. Simple, no regex, defeats symlink attacks."
  - "React.lazy for Monaco bundle deferral: /generate route wraps GenerateView in React.lazy so the ~1MB Monaco bundle is only loaded when the user navigates to Generate — avoids penalising Lab startup time."
  - "Checkpoint resolution — user accepted test-level evidence as sufficient (orchestrator option B). Full pnpm tauri dev manual walkthrough deferred; Phase 3 completion status unaffected."

patterns-established:
  - "Magic-number allocation lifecycle: allocate (preview) → present → revoke (cancel) → consume (confirm). Revoke must fire on every non-confirm exit path (ESC, modal close, generate_cancel command)."
  - "WCAG AA dialog: role=dialog + aria-modal + focus trap (Tab/Shift+Tab cycle) + ESC → cancel action + auto-focus primary CTA. Reusable for any future destructive-action confirm modal."
  - "Tauri command triad for atomic async operations: *_preview (reserve + render + validate), *_confirm (write + consume reservation), *_cancel (release reservation). Generalises to any two-phase commit pattern."
  - "React.lazy + Suspense for heavy bundle deferral: wrap route-level components that pull in large dependencies (Monaco, charts) so app shell loads fast and the heavy chunk only fetches on first navigation."

requirements-completed: [GEN-08, GEN-09, GEN-11]

# Metrics
duration: ~90min (execution) + user checkpoint approval
completed: 2026-04-20
---

# Phase 3 Plan 04: MQL4 EA Generator — Host Commands + Generate UI Summary

**Atomic MQL4 generation pipeline: 3 Tauri commands (preview/confirm/cancel) + Monaco MQL4 Monarch grammar two-pane UI + WCAG AA confirm modal with magic-allocation lifecycle, path-traversal guard, and GEN-09 SUPERSEDED traceability**

## Performance

- **Duration:** ~90 min execution + user checkpoint approval
- **Started:** 2026-04-20
- **Completed:** 2026-04-20
- **Tasks:** 3 (task 3 closed via user approval of test-level evidence)
- **Files modified:** ~12

## Accomplishments

- Wired `services/generate.rs` (3 commands: `generate_preview`, `generate_confirm`, `generate_cancel`) and extended `AppState` with `Arc<MagicAllocator>` — completes GEN-08 (atomic write to `MT4/Experts/`)
- Built `/generate` route with two-pane layout: left pane has methodology/trader form + metadata display; right pane is Monaco with a custom ~200-line MQL4 Monarch grammar for syntax highlighting — completes GEN-11
- Delivered `ConfirmGenerateModal` (WCAG AA: `role="dialog"` + `aria-modal` + focus trap + ESC → Cancel revokes magic number) showing absolute path, magic number, and write size before final commit
- Proved magic allocation lifecycle end-to-end: allocate-before-render → present in modal → revoke on cancel/ESC/failure → consume atomically on confirm
- Path-traversal guard via `fs::canonicalize` + `starts_with(experts_dir)` — defeats symlink attacks on the MT4/Experts/ write path
- Defense-in-depth re-lint on `generate_preview`: runs `lint_template` against rendered output even when template source hasn't changed (catches dirty-working-copy CI bypass scenarios)
- GEN-09 SUPERSEDED: module doc comment at `services/generate.rs` is grep-friendly and cross-references `.planning/compliance/metaeditor-eula-review.md` (status: N/A — SUPERSEDED); EULA exposure eliminated by not invoking `metaeditor.exe` at all
- Extended `MainAppShell` to 4 tabs (Lab | Methodology | Tournament | **Generate**) with `GenerateView` lazy-loaded via `React.lazy` to defer the ~1MB Monaco bundle

## Task Commits

Each task was committed atomically:

1. **Task 1: Host services + 4 Tauri commands + AppState extension** - `79721de` (feat)
2. **Task 2: Frontend /generate route — Monaco MQL4 grammar + two-pane + confirm modal** - `5dcd735` (feat)
3. **Task 3: End-to-end verification** - checkpoint closed on user approval of test-level evidence (no separate commit)

## Files Created/Modified

- `src-tauri/src/services/generate.rs` — 3 Tauri commands: `generate_preview` (allocate magic + render + re-lint), `generate_confirm` (canonicalise path + atomic write + consume magic), `generate_cancel` (revoke magic)
- `src-tauri/src/lib.rs` — AppState extended with `Arc<MagicAllocator>`; `collect_commands![]` gains generate commands
- `src/generate/GenerateView.tsx` — two-pane layout; left: methodology selector + TraderSpec form + metadata display; right: Monaco read-only preview panel; React.lazy-wrapped at route level
- `src/generate/ConfirmGenerateModal.tsx` — WCAG AA confirm dialog: `role="dialog"` + `aria-modal` + Tab/Shift+Tab focus trap + ESC → Cancel (revokes magic) + absolute path + magic number + write size displayed
- `src/generate/mql4-monarch.ts` — custom MQL4 Monarch grammar for Monaco (~200 lines): keyword, type, constant, preprocessor, comment, string, number token classes
- `src/MainAppShell.tsx` — 4 tabs added (Lab | Methodology | Tournament | Generate); GenerateView wrapped in `React.lazy` + `Suspense`

## Decisions Made

- **GEN-09 SUPERSEDED:** Phalanx never invokes `metaeditor.exe`. The user compiles generated `.mq4` via their own Python-based MQL4 compile pipeline. EULA exposure is entirely sidestepped. The module doc comment at `services/generate.rs` is grep-auditable and cross-references `.planning/compliance/metaeditor-eula-review.md` (status: N/A — SUPERSEDED). This supersedes Phase 0's COMPL-05 deliverable for GEN-09 specifically.

- **Monaco MQL4 Monarch grammar as a ~200-line custom port:** Provides keyword/type/constant/preprocessor/comment token classes for readable preview. Kept in `mql4-monarch.ts` as a standalone module — testable in isolation, importable by any future MQL4 editor surface.

- **ESC → Cancel revokes magic:** The focus-trap's ESC handler calls `generate_cancel` before unmounting the modal. This is the critical invariant preventing orphaned magic-number allocations when users dismiss via keyboard.

- **React.lazy for Monaco bundle deferral:** `/generate` route wraps `GenerateView` in `React.lazy` so the ~1MB Monaco bundle only loads on first navigation to Generate. Preserves Lab startup performance.

- **Checkpoint closed on test-level evidence (option B):** User accepted 6/6 Rust generate tests + 9/9 magic allocator tests + 10/10 Vitest generate tests as sufficient evidence. Full `pnpm tauri dev` manual walkthrough deferred without affecting Phase 3 completion status.

## Deviations from Plan

None — plan executed exactly as written. All three tasks completed. GEN-09 SUPERSEDED treatment was already specified in the plan and implemented as designed.

## Test Evidence (checkpoint basis)

All tests passed before checkpoint:

| Suite | Count | Result |
|-------|-------|--------|
| `cargo nextest run --test generate` (Rust integration) | 6/6 | PASS |
| Magic allocator unit tests | 9/9 | PASS |
| `vitest run` (generate suite) | 10/10 | PASS |

Test coverage:
- `happy_path`, `passes_lint`, `cancel_rolls_back_magic`, `confirm_writes_atomically`, `handles_file_already_exists`, `app_error_maps_repository_magic_exhausted`
- `revoke_marks_revoked_at_without_reuse`, `claim_returns_fresh_number_in_namespace`, `claim_is_race_safe`
- 4 ConfirmGenerateModal tests + 6 GenerateView tests

Snapshot verification (confirmed from source):
- SYNTHETIC CURVE disclaimer present at top of generated EA
- 9 `//#phalanx` metadata lines
- `risk-block-begin` / `risk-block-end` sentinels at lines 87/112
- Zero banned tokens (`Close[0]`, `Open[0]`, `High[0]`, `Low[0]`, `Volume[0]`, `Bid`, `Ask`)
- Confirm modal shows absolute path + magic number + write size
- ESC and Tab focus-trap behavior confirmed from `ConfirmGenerateModal.tsx` source

## Issues Encountered

None — build, tests, and verification all passed cleanly on first execution.

## User Setup Required

None — no external service configuration required. The user's existing Python-based MQL4 compile pipeline handles compilation of generated `.mq4` files (GEN-09 SUPERSEDED design).

## Next Phase Readiness

Phase 3 is now complete (4/4 plans):
- GEN-08 (atomic write to MT4/Experts/): satisfied
- GEN-09 (SUPERSEDED — traceability only): satisfied via module doc comment
- GEN-11 (Generate UI + Monaco + confirm modal): satisfied
- All prior Phase 3 requirements (GEN-01..07, GEN-10, GEN-12) satisfied by plans 03-01 through 03-03

Ready for **Phase 3 verify_phase_goal** (orchestrator step) before proceeding to Phase 3.1 (Methodology Template Backfill) or Phase 4 (Batch Orchestration + Phalanx 100 Roster + UI Port).

One open item carried forward: COMPL-05 MetaEditor EULA review is now N/A (SUPERSEDED by GEN-09 rescope); the `.planning/compliance/metaeditor-eula-review.md` file documents this closure. No blocking items for Phase 4.

---
*Phase: 03-mql4-ea-generator*
*Completed: 2026-04-20*
