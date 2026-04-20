# Roadmap: Phalanx

## Overview

Phalanx is built in seven phases that each ship a verifiable, demoable slice of the system — never horizontal layers. Phase 0 lays the Tauri/Rust/SQLite foundation, freezes the methodology JSON Schema, and stands up the disclaimer + demo-only compliance gates. Phase 1 delivers the MT4 `.htm` ingestion vertical slice — drop one report, see one row — gated by a five-broker fixture suite. Phase 2 builds the methodology registry, composite scoring engine (with structural risk filter and walk-forward / OOS-degradation penalty), and tournament state machine; the methodology JSON Schema freezes at this phase's exit. Phase 3 produces the MQL4 EA generator, with a look-ahead lint pass built **before** the first template ships. Phase 4 wires batch orchestration and the prototype UI port together, then stands up the **Phalanx 100 elite roster** by running 500–1000 procedural candidates through a qualifier tournament that applies the full Tournament-mode gate; only candidates that survive earn one of the 100 slots. Phase 5 adds forward-testing on demo broker (with three-source verification) and swaps Hall of Fame personas from synthetic curves to real backtest results. Phase 6 is the polish, brand lock, and final QA + Security + Compliance sign-off before release.

## Phases

**Phase Numbering:**
- Integer phases (0, 1, 2, …): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [x] **Phase 0: Foundation + Compliance Gates** - Tauri/Rust/SQLite scaffold, frozen methodology schema, disclaimer + demo-only gates, onboarding wizard, test infrastructure (completed 2026-04-20)
- [x] **Phase 1: MT4 `.htm` Ingestion Vertical Slice** - Drop one .htm → see one row in Lab; parser passes against ≥5 broker locales (completed 2026-04-20)
- [x] **Phase 2: Methodology Registry + Tournament Scoring + WFO** - Schema-frozen registry, composite score with structural risk filter, walk-forward + OOS-degradation, season state machine (completed 2026-04-20)
- [x] **Phase 3: MQL4 EA Generator (with look-ahead lint)** - Compilable .mq4 produced from `(Methodology, TraderSpec)`; look-ahead lint built **before** first template (completed 2026-04-20)
- [ ] **Phase 3.1: Methodology Template Backfill** — Backfill MQL4 bodies for remaining 7 starter methodologies (SMC, ICT, Malaysian SNR, Wyckoff, Bollinger, EMA-ribbon, harmonic) + byte-identical snapshot coverage per methodology × supported symbol (completes ROADMAP Phase 3 criterion 4)
- [ ] **Phase 4: Batch Orchestration + Phalanx 100 Roster + UI Port** - Generate N EAs in parallel, ingest a directory, sorted leaderboard; stand up the Phalanx 100 elite roster via qualifier tournament; brand-locked UI ported from prototype
- [ ] **Phase 5: Forward-Test on Demo Broker + Hall of Fame** - Top-3 attached to demo with three-source verification; HoF personas swapped from synthetic to real backtest curves
- [ ] **Phase 6: Polish + Final Compliance + Release** - Disclaimer footers everywhere, performance pass, code signing, QA + Security + Compliance sign-off, signed installer

## Phase Details

### Phase 0: Foundation + Compliance Gates
**Goal**: Scaffold the Tauri/Rust/React app, freeze the methodology JSON Schema, stand up the disclaimer + demo-only compliance gates, and ship the onboarding wizard so the app is technically able to run a Tournament-grade backtest.
**Depends on**: Nothing (first phase)
**Requirements**: FOUND-01, FOUND-02, FOUND-03, FOUND-04, FOUND-05, FOUND-06, FOUND-07, ONBOARD-01, ONBOARD-02, ONBOARD-03, ONBOARD-04, ONBOARD-05, COMPL-01, COMPL-03, COMPL-05, METHOD-00, QUAL-01, QUAL-02, QUAL-03, QUAL-04, QUAL-05
**Success Criteria** (what must be TRUE):
  1. User can launch the signed Phalanx desktop app on Windows 11; the app refuses to initialise its database in any OneDrive/Dropbox-synced folder and writes its store under `%LOCALAPPDATA%/Phalanx/`.
  2. On first run the user sees the "not financial advice / past performance ≠ future results" disclaimer and cannot proceed without explicit acknowledgement; acknowledgement is persisted with timestamp.
  3. The first-run wizard walks the user through MT4 path confirmation, demo-broker enrollment (live accounts rejected at the gate), and Tickstory + Dukascopy tick-data setup; bundled sample `.htm` fixtures import successfully end-to-end.
  4. The Cargo workspace builds clean (`cargo nextest`, `cargo deny`, frontend `vitest` all green in CI), `tauri-specta` emits typed bindings, and the methodology JSON Schema validates the bundled sample YAML.
  5. The MetaEditor auto-compile EULA review is documented and signed off, unblocking GEN-09 in Phase 3.
**Plans**: 5/5 plans complete
- [x] 00-01-PLAN.md — Workspace + Tauri scaffold + typed IPC + frameless titlebar + CI on windows-latest (FOUND-01, FOUND-02, FOUND-07, QUAL-01..05)
- [x] 00-02-PLAN.md — Storage (sqlx + migration 0001) + OneDrive refusal + tracing logs + Figment config (FOUND-03..06)
- [x] 00-03-PLAN.md — Methodology JSON Schema FROZEN at v1 + validator crate + bundled sample (METHOD-00; Phase 0 exit gate, unblocks Phase 2)
- [x] 00-04-PLAN.md — Compliance gates: disclaimer constant + COMPL-03 compile-time-absent demo-only (trybuild + audit grep) + COMPL-05 EULA review template (COMPL-01, COMPL-03, COMPL-05)
- [x] 00-05-PLAN.md — Strict server-authoritative onboarding wizard composing all four prior plans (ONBOARD-01..05)

### Phase 1: MT4 `.htm` Ingestion Vertical Slice
**Goal**: Deliver the keystone vertical slice — drop one MT4 Strategy Tester `.htm` into the app, see one parsed row in Lab — with a parser that survives broker-locale chaos and refuses silently-bad data.
**Depends on**: Phase 0
**Requirements**: INGEST-01, INGEST-02, INGEST-03, INGEST-04, INGEST-05, INGEST-06, INGEST-07, INGEST-08, INGEST-09, INGEST-10
**Success Criteria** (what must be TRUE):
  1. User can drag-and-drop a Strategy Tester `.htm` onto the app window (or pick via file dialog) and see one row appear in the Lab leaderboard within 5 seconds, with summary metrics, equity curve, and full trade list visible on drill-in.
  2. The parser passes against committed fixtures from at least 5 brokers — including ≥1 EU broker (decimal-comma) and ≥1 with non-Latin column headers — with snapshot tests gating CI.
  3. When a report's parsed trade count does not match the header total, the import fails loudly with an actionable error pointing to the file and the discrepancy — never a silent truncation.
  4. The Modelling Quality field is surfaced prominently on every imported report; reports below the configurable Tournament floor (default 90%) are clearly badged as Lab-only.
  5. Optimisation reports (multiple parameter sets) are detected and routed separately from single-run reports; embedded GIF charts are stripped without polluting parsed numeric fields.
**Plans**: 4/4 plans complete
- [x] 01-01-PLAN.md — Bespoke Rust parser (`phalanx-mt4-parser` crate) + 5 broker fixtures + insta snapshot tests + property tests (INGEST-01..08) — landed 2026-04-19
- [x] 01-02-PLAN.md — Forward migration `20260420020000_backtest_runs.sql` (drops Phase-0 placeholder; creates `backtest_runs` + `optimization_runs`) + repository modules (no INGEST IDs land here — infrastructure for Plan 03) — landed 2026-04-19
- [x] 01-03-PLAN.md — Tauri ingest service + 4 commands (`ingest_report`, `list_recent_runs`, `get_run`, `get_modelling_quality_floor`) + `phalanx://ingest-progress` events + tauri-specta bindings (INGEST-09, INGEST-10) — landed 2026-04-19
- [x] 01-04-PLAN.md — Frontend Lab view (drop zone + leaderboard + report detail + virtualised trade list + Lightweight Charts equity curve + LTTB downsampler) replacing the Plan 00-05 MainAppShell placeholder (INGEST-09, INGEST-10) — landed 2026-04-19

### Phase 2: Methodology Registry + Tournament Scoring + WFO
**Goal**: Ship the architectural keystone — the methodology JSON Schema (frozen at this phase's exit), the composite scoring engine with structural risk filter and walk-forward / OOS-degradation penalty, and the tournament season state machine. Walk-forward and the structural risk filter must ship in v1; retrofitting later means re-scoring history.
**Depends on**: Phase 1
**Requirements**: METHOD-01, METHOD-02, METHOD-03, METHOD-04, METHOD-05, METHOD-06, METHOD-07, SCORE-01, SCORE-02, SCORE-03, SCORE-04, SCORE-05, SCORE-06, SCORE-07, SCORE-08, TOURN-01, TOURN-02, TOURN-03, TOURN-04, TOURN-05, TOURN-06, TOURN-07, TOURN-08, TOURN-09, TOURN-10
**Success Criteria** (what must be TRUE):
  1. User can submit a backtest in Tournament mode and the system rejects it with a clear, specific reason if any of these are missing or out of bounds: explicit IS+OOS split metadata, modelling quality ≥ floor, spread > 0, ≥ 200 trades, structural risk filter pass.
  2. User can edit any methodology in the in-app editor (Form mode + YAML mode via Monaco), save, and see the registry reload atomically; schema-invalid edits surface inline errors pointing to the offending file and line.
  3. Methodology JSON Schema is **frozen** and tagged `schema_version: 1`; at least 8 starter methodologies (SMC order blocks, ICT Silver Bullet, Malaysian SNR MTF TL, Wyckoff, Donchian breakout, Bollinger MR, EMA-ribbon, harmonic patterns) load and validate at startup.
  4. User can view a per-score breakdown that shows each component (Log R², Sharpe, Sortino, Calmar, Ulcer, monthly consistency, tail-risk penalty, OOS-degradation penalty) and the final composite, with the scoring formula version recorded against every score.
  5. User can advance a season through its phases (Submissions → Backtesting → Judging → Top-3 Selection → Forward-Test → Settlement) and the state persists across app restarts; every gate decision is logged with timestamp + scoring formula version in the audit trail.
  6. Top-3 selection requires ≥ 70% positive OOS windows AND highest composite score AND parameter sensitivity within ±10%/±20% tolerance; methodologies declaring more than 5 free parameters are blocked from the Tournament without an explicit override flag.
**Plans**: 1/4 plans complete (Wave 1: 02-01; Wave 2: 02-02 || 02-03; Wave 3: 02-04)
- [x] 02-01-PLAN.md — Methodology Registry crate expansion + 7 new starter YAMLs (8 total) + atomic save flow + 4 Tauri commands + pre-declared module/AppError-variant infrastructure for Wave 2 plans (METHOD-01..07) — landed 2026-04-20
- [ ] 02-02-PLAN.md — Scoring engine crate (composite formula + tail-risk + OOS-degradation + structural risk filter BEFORE scoring + 200-trade gate + formula version + proptest invariants) + scores migration + eager scoring on ingest (SCORE-01..08)
- [ ] 02-03-PLAN.md — Tournament engine crate (event-sourced season state machine + WFO stepper + Tournament-mode submission gate + top-3 selection + sensitivity check data structure + audit trail) + tournament migration + 5 Tauri commands (TOURN-01..10)
- [ ] 02-04-PLAN.md — Frontend (Methodology Editor route with Form + Monaco YAML mode + Tournament view route with state machine + Lab Score Breakdown panel + Lab leaderboard Score column + MainAppShell tabs) (METHOD-06, SCORE-08 UI surfaces)

### Phase 3: MQL4 EA Generator (with look-ahead lint)
**Goal**: Render compilable `.mq4` from `(Methodology, TraderSpec)` with safety gates that make look-ahead bias and unsafe risk patterns impossible to ship. Build the look-ahead lint **before** the first generator template.
**Depends on**: Phase 2 (frozen methodology schema, proven scoring)
**Requirements**: GEN-01, GEN-02, GEN-03, GEN-04, GEN-05, GEN-06, GEN-07, GEN-08, GEN-09, GEN-10, GEN-11, GEN-12
**Success Criteria** (what must be TRUE):
  1. User can click "Generate EA" for any (methodology, trader) pair and see a syntax-highlighted preview of the rendered MQL4 in-app; on confirm, the file is written atomically (temp + rename) to `MT4/Experts/EA_{TraderName}_{methodology_slug}.mq4` with a metadata header recording methodology, trader spec, generator version, scoring formula version, and the synthetic-curve disclaimer.
  2. The look-ahead lint pass blocks any template that references `Close[0]`, `Open[0]`, `High[0]`, `Low[0]`, `iClose(..,0)`, `Bid`, `Ask`, or `Volume[0]` inside signal-evaluation logic; the lint runs in CI on every commit and on every generation; multi-timeframe lookups must use `iBarShift`, never `0`.
  3. Every generated EA includes mandatory risk management — ATR-based position sizing, ATR-based stop-loss, max position cap, daily and total drawdown halt thresholds, broker-min/max lot clamping, and a magic-number from the SQLite-backed allocator (8000000-8999999 namespace) that cannot collide with other Phalanx EAs.
  4. Every generated EA emits a weekend-close + Friday-cutoff filter, a news-blackout window, and a broker GMT-offset input; CI snapshot tests assert that for every starter methodology × every supported symbol, the rendered MQL4 is byte-identical to the golden snapshot.
  5. (RESCOPED — GEN-09 SUPERSEDED 2026-04-20): Phalanx writes the generated `.mq4` to `MT4/Experts/` via atomic write; the user compiles the EA via their own Python-based MQL4 compile pipeline. Phalanx never invokes `metaeditor.exe` — EULA exposure sidestepped. See `.planning/compliance/metaeditor-eula-review.md` (status: N/A — SUPERSEDED).
  **Note on criterion 4**: Phase 3 ships ONE real MQL4 template body (donchian-breakout-baseline × 2 symbols). Criterion 4's byte-identical snapshot coverage for every starter methodology × every supported symbol is completed by **Phase 3.1** (Methodology Template Backfill) per CONTEXT.md vertical-slice discipline.
**Plans**: 4/4 plans complete (Wave 1: 03-01; Wave 2: 03-02 || 03-03; Wave 3: 03-04)
- [x] 03-01-PLAN.md — `shift_literal` schema extension + `phalanx-mql4-lint` crate + CI lint step + Wave 2/3 placeholder files (GEN-02, GEN-03, GEN-12) — landed 2026-04-20
- [x] 03-02-PLAN.md — `phalanx-mql4-gen` crate + donchian-breakout-baseline real MQL4 template + `_macros.tera` risk block + parameterised 8×N snapshot harness populated at 1×N (GEN-01, GEN-04, GEN-06, GEN-07, GEN-10) — landed 2026-04-20
- [x] 03-03-PLAN.md — Migration `20260420040000_generator.sql` + `magic_numbers` + `ea_files` + `MagicAllocator` (race-safe, never-reclaim) + hardened MT4/Experts/ pre-scan (GEN-05) — landed 2026-04-20
- [x] 03-04-PLAN.md — Host services + 4 Tauri commands + AppState extension + `/generate` route (Monaco MQL4 Monarch + two-pane + confirm modal) + MainAppShell 4-tab extension + GEN-09 SUPERSEDED-in-code comment (GEN-08, GEN-09 [superseded], GEN-11) — landed 2026-04-20

### Phase 3.1: Methodology Template Backfill
**Goal**: Backfill MQL4 bodies for the 7 starter methodologies that Phase 3 left as placeholder, and extend the snapshot harness to cover every methodology × every supported symbol byte-identical.
**Depends on**: Phase 3
**Requirements**: GEN-01, GEN-02, GEN-04, GEN-07, GEN-12 (template-coverage subset — traceability update only; no new REQ-IDs)
**Success Criteria** (what must be TRUE):
  1. All 8 starter methodologies (SMC, ICT, Malaysian SNR, Wyckoff, Donchian, Bollinger, EMA-ribbon, harmonic) ship with real MQL4 template bodies — no remaining placeholders.
  2. CI snapshot harness asserts byte-identical rendering for every methodology × every supported symbol combination; Phase 3's 1×N harness is now populated at 8×N.
  3. CI look-ahead lint passes on all 8 templates on every commit.
**Plans**: TBD

### Phase 4: Batch Orchestration + Phalanx 100 Roster + UI Port
**Goal**: Make the product fully demoable — generate N EAs in parallel for a season, ingest a directory of reports with progress + cancellation, render the brand-locked UI ported from the prototype, and stand up the **Phalanx 100 elite roster** by running 500–1000 procedural candidates through a qualifier tournament that applies the full Tournament-mode gate.
**Depends on**: Phase 3
**Requirements**: BATCH-01, BATCH-02, BATCH-03, BATCH-04, BATCH-05, BATCH-06, POOL-01, POOL-02, POOL-03, POOL-04, POOL-05, POOL-06, POOL-07, POOL-08, POOL-09, UI-01, UI-02, UI-03, UI-04, UI-05, UI-06, UI-07
**Success Criteria** (what must be TRUE):
  1. User can start a tournament season, generate N EAs for N traders in parallel (`tokio::task::JoinSet`), and watch a real-time progress UI showing total / completed / failed (with reasons) / ETA; every long-running operation is cancellable.
  2. User can ingest a directory of `.htm` reports — atomic per-report transactions, parallel parse, progress events streamed via Tauri events (no polling) — and see the leaderboard re-rank on completion without a manual refresh.
  3. User can run a **qualifier tournament** that generates 500–1000 procedural candidates and filters them through the full Tournament-mode pipeline (IS+OOS, modelling quality ≥ 90%, structural risk filter, ≥ 200 trades, OOS-degradation penalty); the top 100 by composite score become the **Phalanx 100** active roster. Failed candidates are recorded in a `qualifier_log` table with the gate they failed.
  4. User can browse the Phalanx 100 active roster — exactly 100 elite personas with archetype-aligned methodology assignments — plus the **Roster Quality Dashboard** showing how many candidates ran, how many passed each qualifier gate, the score distribution, and the cutoff between admitted and rejected. The real-name blocklist prevents accidental collision with public traders. Roster persists across sessions (no silent regeneration); entry/exit happens only via qualifier or replacement cycle.
  5. At season end, traders ranking in the **bottom 10 of the Phalanx 100 for 3 consecutive seasons** are replaced via a candidate-pool re-run; replacement events are logged with rationale.
  6. User can navigate all nine core views (Floor, Leaderboard, Trader Detail, Strategy Lab, Tournament, Live Book, Hall of Fame, Methodology Editor, Settings) with the locked Phalanx visual identity (serif-italic display, gold accents, austere dark palette, military-formation logo) ported from the prototype.
  7. Equity-curve charts (Lightweight Charts canvas) render any series — including 50k+ trade equity — in under 500ms by LTTB-downsampling > 500 points and using binary IPC for payloads > 100KB; Tauri events trigger TanStack Query invalidation, never polling.
**Plans**: TBD

### Phase 5: Forward-Test on Demo Broker + Hall of Fame
**Goal**: Attach top-3 strategies to a demo broker account behind a three-source demo-verification gate that defaults to deny, poll the demo statement directory, surface live-vs-backtest divergence, and swap the Hall of Fame personas from synthetic curves to real backtest results — all behind Compliance + Legal sign-off.
**Depends on**: Phase 4
**Requirements**: FT-01, FT-02, FT-03, FT-04, FT-05, FT-06, FT-07, FT-08, FT-09, FT-10, HOF-01, HOF-02, HOF-03, HOF-04, HOF-05, HOF-06, HOF-07, HOF-08, COMPL-04
**Success Criteria** (what must be TRUE):
  1. User cannot attach a forward-test to any account where demo state is not positively confirmed by all three sources (`accounts.ini` `Server=` pattern, `AccountInfoInteger(ACCOUNT_TRADE_MODE)` via file bridge, broker-name pattern dictionary); default deny is enforced and every verification is logged to the compliance audit table.
  2. User sees a persistent "DEMO ONLY" badge in the app chrome whenever any forward-test is active; if a demo account flips to live mid-session (re-verified on every poll cycle, default 5 minutes), the system halts and alerts immediately.
  3. User can view the FT Dashboard with live equity per top-3 strategy, divergence visualisation against backtest expectation, and halt history; > 30% deviation between live equity and backtest expectation triggers an automatic strategy freeze + alert (the look-ahead-bias canary).
  4. User can browse the six Hall of Fame "inspired-by" personas (Diera Almira, Michael Huddleston, Rayner Teo, Al Brooks, Tom Hougaard, Ross Cameron); each card carries a prominent "HOF · Inspired-by" badge, public-source citation links (with health-check warnings on 404s), and zero fabricated quotes.
  5. Every HoF persona shows a real backtest equity curve (no synthetic Monte Carlo curves on real-name personas in v1); the HoF takedown protocol document and per-persona Compliance + Legal sign-off are committed before any HoF card is publishable.
**Plans**: TBD

### Phase 6: Polish + Final Compliance + Release
**Goal**: Apply disclaimer footers across every backtest detail screen and exported report, run the deletion-failsafe audit (the Musk algorithm Step 2 reflex), pass final QA + Security + Compliance + Accessibility sign-off, sign the binary, and ship the installer + auto-updater manifest.
**Depends on**: Phase 5
**Requirements**: COMPL-02
**Success Criteria** (what must be TRUE):
  1. Every backtest detail screen and every exported report carries the "not financial advice / past performance ≠ future results" disclaimer footer; a screen-by-screen audit is signed off and the audit checklist is committed.
  2. The signed installer (NSIS primary, MSI secondary) installs cleanly per-user on Windows 11, the auto-updater verifies its Ed25519-signed payload against the static manifest, and the bundle ships under the documented size budget.
  3. Final non-negotiable sign-offs are recorded in `.planning/`: QA pass on the full integration test (fixture report → parsed → scored → leaderboard updated end-to-end), Security Engineer review of every PLAN.md, Accessibility Specialist review of every UI surface, and Compliance + Legal release authorisation including the per-jurisdiction posture for v1's launch markets.
  4. The deletion-failsafe audit is complete: the team identifies which features / config knobs / abstractions were over-built and removes ≥ 10% before release (the Musk algorithm Step 2 reflex), with rationale recorded in PROJECT.md Key Decisions.
**Plans**: TBD

## Progress

**Execution Order:**
Phases execute in numeric order: 0 → 1 → 2 → 3 → 4 → 5 → 6 (decimals inserted in numeric order if needed via `/gsd:insert-phase`)

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 0. Foundation + Compliance Gates | 5/5 | Complete    | 2026-04-19 |
| 1. MT4 `.htm` Ingestion Vertical Slice | 1/4 | Complete    | 2026-04-20 |
| 2. Methodology Registry + Tournament Scoring + WFO | 4/4 | Complete   | 2026-04-20 |
| 3. MQL4 EA Generator (with look-ahead lint) | 4/4 | Complete    | 2026-04-20 |
| 3.1. Methodology Template Backfill | 0/TBD | Not started | - |
| 4. Batch Orchestration + Phalanx 100 Roster + UI Port | 0/TBD | Not started | - |
| 5. Forward-Test on Demo Broker + Hall of Fame | 0/TBD | Not started | - |
| 6. Polish + Final Compliance + Release | 0/TBD | Not started | - |

---
*Roadmap created: 2026-04-19*
