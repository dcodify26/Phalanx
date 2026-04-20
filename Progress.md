# Phalanx — Progress Snapshot

**Last updated:** 2026-04-20
**Current branch:** `autopilot/20260419-221845`
**Latest commit:** `0950870 docs(phase-03): complete phase execution`

---

## Where We Are

**Milestone:** v1.0
**Phase just completed:** Phase 3 — MQL4 EA Generator (with look-ahead lint)
**Verification:** passed (5/5 must-haves)

Phalanx now has an end-to-end MQL4 EA generation pipeline: users select a methodology + trader name, see a Monaco-highlighted preview of the rendered `.mq4`, confirm absolute path + magic number + write size in a WCAG-AA modal, and write atomically to `MT4/Experts/`. User compiles the `.mq4` via their existing Python pipeline (GEN-09 SUPERSEDED — Phalanx never invokes `metaeditor.exe`).

---

## Completed Phases

| Phase | Name | Status | Plans | Date |
|-------|------|--------|-------|------|
| 0 | Foundation + Compliance Gates | ✓ Complete | 5/5 | 2026-04-20 |
| 1 | MT4 `.htm` Ingestion Vertical Slice | ✓ Complete | 4/4 | 2026-04-20 |
| 2 | Methodology Registry + Tournament Scoring + WFO | ✓ Complete | 4/4 | 2026-04-20 |
| 3 | MQL4 EA Generator (with look-ahead lint) | ✓ Complete | 4/4 | 2026-04-20 |

### Phase 3 Highlights

- **`phalanx-mql4-lint`** crate — 4 rules (banned_tokens, shift_guard, ibarshift_zero, ordersend_sl) shipping BEFORE any template body per PROJECT.md lint-first discipline
- **`phalanx-mql4-gen`** crate — Tera autoescape OFF, metadata header prepended in Rust (disclaimer architecturally un-droppable), goal-backward lint-integration test (render → 0 findings)
- **`donchian-breakout-baseline.v1.tera`** — first real 195-line MQL4 template; `_macros.tera` shared risk block with sentinel comments
- **`MagicAllocator`** — race-safe claim in 8_000_000..8_999_999 namespace, never-reclaim, 900k exhaustion canary, hardened MT4/Experts/ pre-scan (2MiB/500ms/symlink/malformed guards)
- **Generate UI** — Monaco + custom MQL4 Monarch grammar, two-pane `/generate` route, `ConfirmGenerateModal` (focus trap + ESC→Cancel→revoke), 4-tab MainAppShell

Test totals: 6/6 host generate + 9/9 magic allocator + 10/10 Vitest generate — all green. 277→310+ workspace tests.

---

## Pending / Next

### Immediate (pick one)

**Option A — Phase 3.1: Methodology Template Backfill (scheduled)**
Backfill MQL4 bodies for the 7 remaining starter methodologies (SMC, ICT, Malaysian SNR, Wyckoff, Bollinger, EMA-ribbon, harmonic) + byte-identical snapshot coverage per methodology × supported symbol. Completes ROADMAP success criterion 4 that was explicitly carved out of Phase 3 per `03-CONTEXT.md` vertical-slice discipline.

```
/gsd:plan-phase 3.1
```

**Option B — Skip 3.1 for now, jump to Phase 4**
Batch Orchestration + Phalanx 100 Roster + UI Port. Phase 4's batch generation may drive which methodology bodies are needed first (user-preference-driven rather than completionist). 3.1 can still slot in later.

```
/gsd:discuss-phase 4
```

**Option C — Exercise the deferred manual UAT walkthrough**
The `pnpm tauri dev` end-to-end click-through from Plan 03-04's human-verify checkpoint was deferred in favour of test-level evidence. Not blocking — can run any time.

```
/gsd:verify-work 3
```

### Future Phases (ROADMAP order)

| Phase | Name | Status |
|-------|------|--------|
| 3.1 | Methodology Template Backfill | Planned (row exists in ROADMAP.md) |
| 4 | Batch Orchestration + Phalanx 100 Roster + UI Port | Not planned |
| 5 | Forward-Test on Demo Broker + Hall of Fame | Not planned |
| 6 | Polish + Final Compliance + Release | Not planned |

---

## Open Todos (carried forward)

From `.planning/STATE.md` pending-todos:

1. **Disclaimer copy** in `phalanx/resources/disclaimer/v1.md` is a placeholder; final wording awaits Compliance review at Phase 0 sign-off.
2. **Phase 1.x quality-of-life:** swap synthesised broker fixtures for real demo-broker exports per `phalanx-mt4-parser/tests/fixtures/README.md` acquisition guide.
3. **Phase 1.x quality-of-life:** add header-table i18n label dictionary so a real Exness export with Cyrillic header labels parses without further `header.rs` work.
4. **Plan 03-04 deferred UAT:** manual `pnpm tauri dev` end-to-end walkthrough of the Generate flow (modal, magic revoke on cancel, on-disk file byte-match, reload magic-never-reuses). Test-level evidence accepted in lieu; full walkthrough still recommended before v1 cut.

### Resolved / Superseded

- **COMPL-05 (MetaEditor auto-compile EULA review)** — **SUPERSEDED** 2026-04-20. Phalanx no longer plans to invoke `metaeditor.exe`. User owns compile via their existing Python-based MQL4 compile pipeline. See `.planning/compliance/metaeditor-eula-review.md`.
- **Tera vs askama template-engine decision** — **Resolved**: Tera (per `03-CONTEXT.md` expert roundtable + `.planning/research/ARCHITECTURE.md` Decision 4). ARCHITECTURE.md disqualifies askama because the methodology editor must work without recompile.

---

## Locked Decisions (carry forward to future phases)

These were settled in completed phases and should NOT be relitigated:

- **Tech stack:** Tauri 2 + Rust + React/Vite + SQLite — Electron disqualified.
- **Storage:** SQLite local + UUID PKs + `created_at/updated_at/deleted_at` timestamps (sync-ready foundation, no sync engine in v1).
- **Methodology JSON Schema:** FROZEN at `schema_version: 1`. Only add-only extensions allowed (Phase 3 added `shift_literal` kind — v1 preserved).
- **Demo-only enforcement:** compile-time absent — no `AccountKind::Live` variant exists. `trybuild` test + audit script + source-tree markers. COMPL-03.
- **Brand:** serif-italic display, gold accents, austere dark palette. No relitigation.
- **Smooth-curve thesis is exploitable** — structural risk filter runs BEFORE scoring (Phase 2), not inside metrics. Martingale/grid detection in `phalanx-scoring`.
- **Vertical slices, not horizontal layers** — every phase ships an end-to-end demoable artefact (e.g., Phase 3 shipped 1 real methodology; Phase 3.1 backfills the other 7).
- **Generator compile step** — user's Python pipeline, not Phalanx. GEN-09 SUPERSEDED.
- **Scoring formula version:** locked at `SCORING_FORMULA_VERSION = 1`. Every scored row carries this constant.
- **Magic-number namespace:** 8_000_000..8_999_999, never reclaim.

---

## How to Resume Work

1. **Check in:**
   ```bash
   /gsd:progress        # status summary + routing suggestion
   /gsd:resume-work     # resume mid-phase with full context (if mid-phase)
   ```

2. **Or jump straight to the next step (pick one of the Immediate options above):**
   - `/gsd:plan-phase 3.1` — plan Phase 3.1 (template backfill)
   - `/gsd:discuss-phase 4` — capture Phase 4 decisions (skip 3.1 for now)
   - `/gsd:verify-work 3` — deferred Phase 3 UAT walkthrough

3. **Recommended before any plan-phase call:**
   - `/clear` for a fresh context window, then re-invoke.

---

## Key Files

- **`.planning/PROJECT.md`** — project brief + objectives + constraints
- **`.planning/REQUIREMENTS.md`** — 110 v1 REQ-IDs across 14 categories
- **`.planning/ROADMAP.md`** — 7-phase vertical-slice plan + Phase 3.1 row
- **`.planning/STATE.md`** — accumulated decisions + session continuity
- **`.planning/research/`** — STACK/FEATURES/ARCHITECTURE/PITFALLS/SUMMARY
- **`.planning/phases/03-mql4-ea-generator/`** — Phase 3 artifacts (CONTEXT, RESEARCH, 4 PLANs, 4 SUMMARYs, VERIFICATION)
- **`CLAUDE.md`** — project-specific Claude guidelines (top-1% standard, Musk algorithm, non-negotiable standards)
- **`.planning/compliance/metaeditor-eula-review.md`** — GEN-09 SUPERSEDED rationale (historical)

---

*This file is a working snapshot — regenerate via `/gsd:progress` or overwrite at the end of any phase.*
