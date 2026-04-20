---
phase: 01-mt4-htm-ingestion-vertical-slice
verified: 2026-04-19T05:05:00Z
status: passed
score: 5/5 success criteria verified, 10/10 REQ-IDs satisfied
re_verification: false
human_verification:
  - test: "End-to-end real-broker drag-drop on a running Tauri build"
    expected: "Drop a real (non-fixture) MT4 .htm onto the running app window; row appears in Lab leaderboard within 5s; click row -> ReportDetail mounts with summary card, equity-curve chart canvas, virtualised trade list."
    why_human: "OS-level drag-drop hits the Tauri webview drop handler — only reachable on a real running build. Vitest covers the JS-layer flow (LabView.test.tsx) but the Tauri+OS integration is environment-dependent (Playwright smoke spec is documented .skip per Plan 01-04 deviation note 4)."
  - test: "Real-broker fixture validation"
    expected: "Replace one synthesised fixture (e.g. icmarkets-xauusd-2024-12.htm) with a real MT4 export from that broker; cargo insta test --accept after manual diff review; snapshot stays green."
    why_human: "Phase 1 ships synthesised fixtures with reproducible RNG seeds (per RESEARCH §6 + tests/fixtures/README.md acquisition guide). Real-broker fixture acquisition is explicitly Phase 1.x quality-of-life. The synthesis is auditable (committed _generate_fixtures.py) and the parser surface contract is locked, but proving the parser handles real broker chaos requires real broker exports."
  - test: "5MB+ .htm with embedded GIFs end-to-end"
    expected: "Drop a real broker report containing inline base64-encoded equity-curve GIFs; gif_strip evicts them in <1s; parsed numeric fields are not polluted; equity curve in the chart matches the trade list reconstruction (not the embedded GIF)."
    why_human: "The 5MB synthetic GIF unit test (gif_strip.rs five_mb_synthetic_gif_collapses_to_under_5_percent) proves the byte-level state machine; the README documents that real broker reports balloon with GIFs. Confirming end-to-end against a real GIF-laden report is a final-mile sanity check best done by hand."
---

# Phase 1: MT4 .htm Ingestion Vertical Slice — Verification Report

**Phase Goal:** Drop one MT4 Strategy Tester `.htm` into the app, see one parsed row in Lab — with a parser that survives broker-locale chaos and refuses silently-bad data.
**Verified:** 2026-04-19T05:05:00Z
**Status:** PASSED
**Re-verification:** No — initial verification

---

## Goal Achievement

### Observable Truths (Phase 1 Success Criteria from ROADMAP.md)

| #   | Truth | Status | Evidence |
| --- | ----- | ------ | -------- |
| 1 | User can drag-drop / pick a .htm and see one row in Lab leaderboard within 5s with summary, equity curve, and trade list visible on drill-in | VERIFIED (programmatic) + human-verifiable for real OS drag | DropZone.tsx uses `getCurrentWebview().onDragDropEvent` (OS-level paths, NOT HTML5); LabView wires DropZone -> useIngestReport mutation -> invalidates `['imported-reports']` query -> Leaderboard rerenders with new row -> useIngestReport.onSuccess auto-selects via `setSelectedId(outcome.id)` -> ReportDetail mounts with SummaryCard + EquityCurveChart (Lightweight Charts v5) + TradeList (TanStack virtualizer). End-to-end backend timing: ingest_ic_markets_fixture_succeeds_into_backtest_runs runs in 81ms (200-trade fixture). LabView.test.tsx case 2 proves JS-layer click row -> getRun -> ReportDetail mounts. |
| 2 | Parser passes against ≥5 broker fixtures incl. ≥1 EU decimal-comma + ≥1 non-Latin headers; snapshot tests gate CI | VERIFIED | 6 fixtures in `tests/fixtures/`: icmarkets-xauusd (dot/EN), pepperstone-eurusd (**comma**/EN), xm-gbpjpy (**comma**/EN), exness-xauusd (**Cyrillic** headers + Windows-1251 body), icmarkets-eurusd (dot/EN), alpari-eurusd-optimization. 6 .snap files committed. `cargo nextest run -p phalanx-mt4-parser --test snapshot` = 6/6 PASS in 0.124s. README documents synthesis provenance + Phase 1.x real-broker swap path. |
| 3 | Trade-count mismatch -> hard actionable error pointing to file + discrepancy; never silent truncation | VERIFIED | `ParserError::TradeCountMismatch { expected_from_header, parsed_round_trips, unmatched_open_orders }` in error.rs:30 with thiserror Display: "trade-count mismatch: header reports {N}, parsed {M} round-trips ({K} open at end)". Hard `Err` returned from `trades::validate_count` (trades.rs:353), called by `parse_report` (lib.rs:126). Inline test parse_report_fires_trade_count_mismatch (lib.rs:224) + integration test ingest_mismatched_trade_count_returns_parser_error (tests/ingest.rs) both pass. AppError::Parser wraps for IPC; classifyIngestError surfaces to user. |
| 4 | Modelling Quality field surfaced prominently; reports below configurable Tournament floor (default 90%) badged as Lab-only | VERIFIED | `ModellingQualityBadge.tsx` three-state: pct >= floor -> "Tournament" gold; 25 <= pct < floor -> "Lab-only" amber; pct < 25 -> "Synthetic" red. Floor injected as prop. `commands.getModellingQualityFloor()` returns `state.config.tournament.modelling_quality_floor_pct` (default 90.0 from TournamentConfig). LabView caches via useQuery key ['mq-floor'] staleTime Infinity. Badge renders on every Leaderboard row + ReportDetail header. ModellingQualityBadge.test.tsx 6 cases incl. boundary conditions all pass. config_loader_tournament_floor_default_is_90 + env-override tests pass. |
| 5 | Optimization reports detected + routed separately from single-run; embedded GIF charts stripped without polluting parsed numeric fields | VERIFIED | `optimization::detect` runs in parse_report (lib.rs:118); ReportKind::Optimization routes to `OptimizationRun` -> service layer matches and calls `optimization_runs::insert_optimization_run` (services/ingest.rs:243-271) — separate table per migration `20260420020000_backtest_runs.sql:76-93`. ingest_optimization_fixture_routes_to_optimization_runs test proves backtest_runs::count == 0 + optimization_runs has the row. GIF strip is the FIRST stage (lib.rs:109 — runs on raw bytes BEFORE encoding decode); byte-level state machine in gif_strip.rs preserves all non-img bytes byte-for-byte; tests/properties.rs `gif_strip_idempotent` proptest passes (256 generated cases). |

**Score:** 5/5 truths VERIFIED

---

### Required Artifacts (Three-level check: exists / substantive / wired)

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `phalanx-mt4-parser/src/lib.rs` | parse_report orchestrator + ParsedReport enum | VERIFIED | 248 lines; Single + Optimization variants; orchestrator chains gif_strip -> encoding -> locale -> dom -> dispatch; trade-count gate at line 126; 3 inline E2E tests |
| `phalanx-mt4-parser/src/error.rs` | TradeCountMismatch + 8 stage-tagged variants | VERIFIED | 9 variants with thiserror Display; TradeCountMismatch at line 30 with structured 3-count payload |
| `phalanx-mt4-parser/src/gif_strip.rs` | Byte-level state machine, runs before encoding | VERIFIED | strip(bytes) -> Vec<u8>; case-insensitive `<img>` match; preserves non-img bytes byte-for-byte; called at lib.rs:109 (Stage 1) BEFORE encoding decode |
| `phalanx-mt4-parser/tests/snapshot.rs` | One #[test] per fixture; insta gate | VERIFIED | 6 tests; each asserts load-bearing invariants (locale, encoding, broker substring, symbol, total_trades) explicitly + insta JSON snapshot with redactions; all 6 pass |
| `phalanx-mt4-parser/tests/fixtures/` | ≥5 single-run + 1 optimization | VERIFIED | 5 single + 1 optimization (alpari) + README + _generate_fixtures.py; matrix covers dot+comma+Cyrillic+Windows-1251 |
| `migrations/20260420020000_backtest_runs.sql` | Drops placeholder; creates backtest_runs (28 cols) + optimization_runs (15 cols) | VERIFIED | DROP IF EXISTS placeholder; CREATE backtest_runs (28 cols incl. UUID PK + source_hash UNIQUE + Decimal-as-TEXT + JSON blobs + lifecycle); CREATE optimization_runs (15 cols); 5 indexes; schema_versions row 2 |
| `phalanx-repository/src/backtest_runs.rs` | SingleRunInput + insert/find/get/list/count | VERIFIED | All 5 functions present; BacktestRunRow with TryFrom<RawRow>; 7 integration tests pass |
| `phalanx-repository/src/optimization_runs.rs` | OptimizationRunInput + insert/find/get | VERIFIED | Symmetric to backtest_runs; pre-serialised parameter_sets_json input avoids circular dep |
| `src-tauri/src/services/ingest.rs` | run + run_inner + IngestProgress + IngestOutcome + StoredKind | VERIFIED | 282 lines; 5-stage pipeline (validate path -> Reading -> Hashing+sha256 -> dedup pre-check both tables -> Parsing -> Persisting -> Done); AlreadyImported short-circuit; emit closure has + Send bound; INGEST_PROGRESS_EVENT const = "phalanx://ingest-progress" |
| `src-tauri/src/commands/ingest.rs` | 4 commands + type-marker + payload types | VERIFIED | ingest_report, list_recent_runs, get_run, get_modelling_quality_floor + _ingest_progress_type_marker; BacktestRunSummary + BacktestRunDetail with specta::Type derives |
| `src-tauri/src/config.rs` | TournamentConfig.modelling_quality_floor_pct | VERIFIED | Default 90.0; env override PHALANX__TOURNAMENT__MODELLING_QUALITY_FLOOR_PCT; 2 config tests pass |
| `src-tauri/src/error.rs` | AppError::Parser + Repository + AlreadyImported + From<RepositoryError> | VERIFIED | 3 new variants; structured-to-string collapse via existing String-deferred specta::Type |
| `src-tauri/src/tests/ingest.rs` | 6 integration tests | VERIFIED | All 6 pass: ic-markets E2E + dedup short-circuit + bad path + bad extension + alpari optimization routing + trade-count mismatch |
| `phalanx/src/ipc/bindings.ts` | 4 commands + IngestProgress + IngestOutcome + StoredKind + BacktestRunSummary + BacktestRunDetail | VERIFIED | All present; IngestProgress is 6-variant discriminated union (line 253); commands.ingestReport/listRecentRuns/getRun/getModellingQualityFloor (lines 81-121) |
| `phalanx/src/lab/DropZone.tsx` | Tauri OS-level drag-drop + file-picker fallback | VERIFIED | Uses `getCurrentWebview().onDragDropEvent` (line 40 — NOT HTML5); plugin-dialog open() with htm/html filter; full + compact modes; 7 vitest cases pass |
| `phalanx/src/lab/LabView.tsx` | Top-level layout, wires drop -> ingest -> select | VERIFIED | 107 lines; useIngestReport.mutate(path) on drop; auto-selects outcome.id in onSuccess; renders DropZone + Leaderboard + (selectedId && detail.data && ReportDetail) + ProgressIndicator |
| `phalanx/src/lab/Leaderboard.tsx` | Single-row-per-report table + click-to-select + per-row badge | VERIFIED | Renders BacktestRunSummary[] with broker/symbol/period/quality-badge/profit/trades/dd/imported columns; data-testid + data-row-id + data-selected per row; aria-label + Enter/Space keyboard support |
| `phalanx/src/lab/ReportDetail.tsx` | Header + SummaryCard + EquityCurveChart + TradeList | VERIFIED | All 4 surfaces; ModellingQualityBadge in header; 10-field SummaryCard; full-screen toggle |
| `phalanx/src/lab/EquityCurveChart.tsx` | Lightweight Charts v5 + LTTB downsample > 500 + same-second dedup | VERIFIED | createChart + chart.addSeries(LineSeries, ...) (v5 API); LTTB at threshold 500; same-second dedup before setData (Lightweight Charts requires strictly increasing time); chart.remove() cleanup |
| `phalanx/src/lab/TradeList.tsx` | @tanstack/react-virtual + rowsFor flatten | VERIFIED | Virtualizer counts flattened Row[] (RoundTrip -> 2 rows, OpenAtEnd -> 1, BalanceEvent -> 1); 32px row + overscan 8; sticky thead in single scroll container |
| `phalanx/src/lab/ModellingQualityBadge.tsx` | Three-state badge per server floor | VERIFIED | pct >= floor -> Tournament gold; 25-floor -> Lab-only amber; <25 -> Synthetic red; floor as prop; 6 vitest cases |
| `phalanx/src/lab/lttb.ts` | Pure LTTB downsampler | VERIFIED | ~85 lines; 8 vitest cases incl. peak preservation within 5% on 1000-point sine |
| `phalanx/src/onboarding/MainAppShell.tsx` | Renders LabView; preserves StartTournamentButton (ONBOARD-04 chokepoint) | VERIFIED | imports LabView from "../lab/LabView" (line 15) + StartTournamentButton from "./TickDataWizardModal" (line 16); renders both; router.test.tsx 3/3 pass — server-authoritative chokepoint contract intact |

**Total artifacts: 23/23 VERIFIED at all three levels (exists, substantive, wired).**

---

### Key Link Verification (Wiring)

| From | To | Via | Status | Details |
| ---- | -- | --- | ------ | ------- |
| DropZone | LabView | onIngestStart prop -> useIngestReport.mutate | WIRED | LabView.tsx:44-55 handleIngest callback wraps mutate; setSelectedId(outcome.id) on success |
| useIngestReport | useImportedReports | Query invalidation `['imported-reports']` | WIRED | useIngestReport.ts:28 invalidateQueries on success; useImportedReports.ts uses same key |
| Leaderboard row click | ReportDetail | onSelect(id) -> useReportDetail(id) -> ReportDetail mount | WIRED | LabView.tsx:99 conditional render `{selectedId && detail.data && <ReportDetail ...>}`; useReportDetail.ts enabled: !!id |
| LabView | ProgressIndicator | listen to phalanx://ingest-progress event | WIRED | ProgressIndicator.tsx subscribes via @tauri-apps/api/event listen() |
| Backend services::ingest::run | Frontend ProgressIndicator | app.emit("phalanx://ingest-progress", payload) | WIRED | services/ingest.rs:110 emit; INGEST_PROGRESS_EVENT const used both sides |
| commands.ingestReport | services::ingest::run | Tauri command -> service layer | WIRED | commands/ingest.rs:103 `crate::services::ingest::run(&state.db, &app, &path).await` |
| services::ingest | parse_report (parser crate) | phalanx_mt4_parser::parse_report(&bytes) | WIRED | services/ingest.rs:214; AppError::Parser wraps ParserError |
| services::ingest::Single | backtest_runs::insert_single_run | Repository write | WIRED | services/ingest.rs:226-240 destructures SingleRun into SingleRunInput |
| services::ingest::Optimization | optimization_runs::insert_optimization_run | Repository write (separate table) | WIRED | services/ingest.rs:253-270; serialises parameter_sets via serde_json::to_string |
| Dedup pre-check | both tables | find_by_source_hash on backtest_runs THEN optimization_runs | WIRED | services/ingest.rs:181-208; returns IngestOutcome::AlreadyImported short-circuit |
| ModellingQualityBadge | server floor | commands.getModellingQualityFloor -> useQuery -> prop | WIRED | LabView.tsx:33-41 useQuery key ['mq-floor'] staleTime Infinity; floor passed to Leaderboard + ReportDetail |
| EquityCurveChart | trade list reconstruction | BacktestRunDetail.equity_points (server-reconstructed from trades) | WIRED | equity::reconstruct called in parse_report (lib.rs:127); persisted as JSON; round-tripped through get_run -> EquityCurveChart points prop |

**Total key links: 12/12 WIRED. Zero orphans, zero stubs, zero partial wiring.**

---

### Requirements Coverage

| REQ-ID | Source Plan | Description | Status | Evidence |
| ------ | ---------- | ----------- | ------ | -------- |
| INGEST-01 | 01-01 | Parse MT4 .htm across ≥5 broker locales (EU comma, US dot, ≥1 non-Latin headers) | SATISFIED | 5 single-run fixtures: 3 dot + 2 comma + 1 Cyrillic-headers; snapshot tests pass |
| INGEST-02 | 01-01 | Auto-detect file encoding via encoding_rs | SATISFIED | encoding.rs: BOM -> meta-charset -> UTF-8 strict -> Windows-1252 fallback; Exness fixture (Windows-1251) round-trips intact |
| INGEST-03 | 01-01 | Extract summary metrics (deposit, profit, drawdown, MQ, broker, build, symbol, period, spread) | SATISFIED | header.rs label-driven row lookup with English + nullable parsing; SummaryMetrics struct surfaces in BacktestRunDetail |
| INGEST-04 | 01-01 | Extract complete trade list (timestamps, type, lot, prices, SL/TP, profit, balance) | SATISFIED | trades.rs ColumnKind classifier (EN+RU); pairs by Order id; Trade::RoundTrip/OpenAtEnd/BalanceEvent variants |
| INGEST-05 | 01-01 | Reconstruct equity curve with pre-trade + post-trade balance | SATISFIED | equity.rs: Initial + PreTrade + PostTrade per closed RoundTrip; BalanceEvent emits one PostTrade; rendered by EquityCurveChart |
| INGEST-06 | 01-01 | Trade-count validation — hard fail on mismatch | SATISFIED | ParserError::TradeCountMismatch hard Err; trades::validate_count called from parse_report; integration test ingest_mismatched_trade_count_returns_parser_error proves end-to-end propagation through AppError::Parser |
| INGEST-07 | 01-01 | Optimisation reports routed separately from single-run | SATISFIED | optimization::detect at parse time; ParsedReport::Optimization variant; service layer routes to optimization_runs table; ingest_optimization_fixture_routes_to_optimization_runs test confirms |
| INGEST-08 | 01-01 | Strip embedded GIF charts without polluting data | SATISFIED | gif_strip.rs byte-level state machine; runs FIRST in pipeline (before encoding decode); five_mb_synthetic_gif_collapses_to_under_5_percent test + gif_strip_idempotent proptest |
| INGEST-09 | 01-03 + 01-04 | Manual import flow — drag-drop or pick; visible in Lab within seconds | SATISFIED | DropZone OS-level drag + file picker; useIngestReport mutation; backend E2E in 81ms (well under 5s); LabView auto-selects on success; LabView.test.tsx case 2 confirms ReportDetail mount |
| INGEST-10 | 01-03 + 01-04 | Modelling Quality surfaced prominently; configurable Tournament floor (default 90%) | SATISFIED | TournamentConfig.modelling_quality_floor_pct default 90.0 + env override; commands.getModellingQualityFloor; ModellingQualityBadge three-state with floor as prop; renders on every leaderboard row + report detail header |

**Total: 10/10 REQ-IDs SATISFIED. Zero ORPHANED, zero BLOCKED.**

REQUIREMENTS.md maps INGEST-01..10 to Phase 1 — every ID is claimed by at least one Plan's `requirements-completed` and verified with concrete artifact + behavioral evidence.

---

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| (none) | — | — | — | No TODOs, no placeholders, no empty `return null` stubs, no `console.log`-only handlers, no unimplemented Response.json shells in production code paths |

The only "deferred" items are explicitly documented:
- Real-broker fixture acquisition (Phase 1.x quality-of-life per RESEARCH §6 + tests/fixtures/README.md — synthesis is auditable + reproducible)
- Playwright smoke spec at `test/e2e/ingest.smoke.spec.ts` is `.skip`'d with documented Phase 4 unblock note (vitest LabView.test.tsx covers the JS-layer flow)
- AppError::AlreadyImported variant reserved for Phase 4 batch-concurrency UNIQUE-race translation (not a stub — service-layer dedup pre-check returns IngestOutcome::AlreadyImported as Ok today)

These are scope-correct deferrals, not stubs hiding incomplete work.

---

### Build / Test Gate Results

| Gate | Expected | Actual | Status |
| ---- | -------- | ------ | ------ |
| `cargo build --workspace` | clean | Finished `dev` profile in 13.59s, no warnings | PASS |
| `cargo nextest run --workspace --no-fail-fast` | 166+ pass | 166 passed, 2 skipped | PASS |
| `cargo nextest run -p phalanx-mt4-parser --test snapshot` | 6/6 pass | 6 passed in 0.124s | PASS |
| `cargo nextest run -p phalanx-app --test ingest` | 6/6 pass | 6 passed in 0.092s | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean | Finished, no warnings | PASS |
| `pnpm tsc --noEmit` | clean | clean (no output = clean) | PASS |
| `pnpm vitest run` | 38+ pass | 38 passed across 9 files in 2.30s | PASS |
| `pnpm vite build` | bundle <600 kB gz | 458.25 kB raw / **141.38 kB gz** | PASS (well under budget) |

---

### Human Verification Required

While all programmatic checks pass and the goal is achieved at the codebase level, three items would benefit from final human eyes (NOT blockers — supplementary confidence):

#### 1. End-to-end real-broker drag-drop on a running Tauri build

**Test:** Build the Tauri app (`pnpm tauri dev`); drag a real (non-fixture) MT4 Strategy Tester `.htm` from File Explorer onto the app window.
**Expected:** Row appears in Lab leaderboard within 5 seconds; ProgressIndicator shows Reading/Hashing/Parsing/Persisting/Done in sequence; click row -> ReportDetail mounts with summary card, equity-curve chart canvas (gold #c9a84a line on dark bg), virtualised trade list scrolling smoothly.
**Why human:** OS-level drag-drop hits the Tauri webview drop handler — only reachable on a real running build. Vitest covers the JS-layer flow (LabView.test.tsx) but the Tauri+OS integration is environment-dependent (Playwright smoke spec is documented `.skip` per Plan 01-04 deviation note 4).

#### 2. Real-broker fixture validation

**Test:** Replace one synthesised fixture (e.g. `icmarkets-xauusd-2024-12.htm`) with a real MT4 export from that broker; run `cargo insta test --accept` after manual diff review of the `.snap` change.
**Expected:** Snapshot updates cleanly; no parser errors; modelling quality + trade count + broker line round-trip intact; per-test invariant assertions still hold.
**Why human:** Phase 1 ships synthesised fixtures with reproducible RNG seeds (per RESEARCH §6 + `tests/fixtures/README.md` acquisition guide). Real-broker fixture acquisition is explicitly Phase 1.x quality-of-life. The synthesis is auditable (committed `_generate_fixtures.py`) and the parser surface contract is locked, but proving the parser handles real broker chaos requires real broker exports.

#### 3. Real GIF-laden broker report end-to-end

**Test:** Drop a real broker report containing inline base64-encoded equity-curve GIFs (typical of older broker MT4 builds).
**Expected:** `gif_strip` evicts them in <1s; parsed numeric fields are not polluted; equity curve in the chart matches the trade-list reconstruction (not the embedded GIF visual).
**Why human:** The 5MB synthetic GIF unit test (`gif_strip.rs` `five_mb_synthetic_gif_collapses_to_under_5_percent`) proves the byte-level state machine; the README documents that real broker reports balloon with GIFs. Confirming end-to-end against a real GIF-laden report is a final-mile sanity check best done by hand.

---

### Gaps Summary

**No gaps found.** All 5 ROADMAP success criteria verified, all 10 INGEST REQ-IDs satisfied with concrete evidence, all 23 must-have artifacts present + substantive + wired, all 12 key links wired, all 8 build/test gates green.

The Phase 1 keystone is delivered: drop one MT4 Strategy Tester `.htm` into the Lab, see one row appear in <5s with summary metrics + equity curve + trade list visible on drill-in. Parser handles dot/comma + UTF-8/Windows-1251 + English/Cyrillic headers. Trade-count mismatch is a hard `Err` with structured 3-count payload. Modelling Quality is surfaced via three-state badge with server-configurable floor. Optimization reports route to a separate table. Embedded GIFs strip before encoding decode.

The three "human verification required" items above are NOT blockers — they are supplementary real-broker / real-OS validations that are out of programmatic reach. The code base achieves the Phase 1 goal as written.

**Phase 2 readiness:** No blockers. The Phase 2 scoring engine reads `BacktestRunDetail.trades` + `equity_points` from the same `commands.getRun` payload Plan 01-04's ReportDetail consumes; the wire format is locked. The methodology JSON Schema (frozen at Phase 0 exit) and the parsed report shape (frozen by Plan 01-01) are the two architectural keystones Phase 2 builds on.

---

*Verified: 2026-04-19T05:05:00Z*
*Verifier: Claude (gsd-verifier)*
