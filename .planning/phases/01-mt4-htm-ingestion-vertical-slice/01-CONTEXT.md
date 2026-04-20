---
tentative: true
generated_by: autopilot/20260419-221845 (iter 2)
generated_reason: "Autopilot Route B — no CONTEXT.md, no opportunity for /gsd:discuss-phase mid-run. Decisions auto-derived from PROJECT.md + REQUIREMENTS.md + ROADMAP.md + 00-RESEARCH.md (Phase 1 parser research already done at project init) + Phase 0 outcome. User reviews + ACKs in REVIEW-20260419-221845.md morning queue."
---

# Phase 1: MT4 .htm Ingestion Vertical Slice — Context

**Gathered:** 2026-04-20 (autopilot tentative)
**Status:** Ready for planning (tentative — pending human ACK)

<domain>
## Phase Boundary

Drop one MT4 Strategy Tester `.htm` report into the app, see one parsed row in Lab — with a parser that survives broker-locale chaos and refuses silently-bad data. Foundation only — no methodology registry usage (Phase 2), no MQL4 generation (Phase 3), no batch orchestration (Phase 4), no scoring beyond the bare metrics extracted from the report.

Requirements covered: INGEST-01..10.

</domain>

<decisions>
## Implementation Decisions (tentative — auto-derived)

### Ingestion UX
- **Both** drag-drop AND file picker. Drag-drop on the Lab view's empty state and main canvas; file picker via top-bar action button. The Phase 0 sample fixture flow established the one-click import pattern; production import wants both modalities.
- Single file at a time in Phase 1. Multi-file directory ingest is Phase 4 (BATCH-03). Don't prematurely conflate.
- Visual progress indicator for files > 5 MB (some broker reports balloon with embedded GIFs). Otherwise instant.

### Parser strategy
- **Bespoke Rust parser** in the existing `phalanx-mt4-parser` pure-domain crate (already stubbed in Plan 00-01). No external library — research SUMMARY confirmed nothing mainstream exists.
- Use `scraper 0.20` for HTML parsing + `encoding_rs` for locale-aware decode + `rust_decimal 1.36` for money math. All three already in workspace deps from Plan 00-02.
- **Layered detection**: encoding → locale (decimal-comma vs decimal-dot) → MT4 build version → broker-name. Each detection stage logs to `tracing` and is recoverable from missing values via documented defaults.
- **Trade-count validation** is a hard gate per INGEST-06 — if the parsed trade count doesn't match the header total, ingestion fails with an actionable error (file path + expected vs actual count + offending line if findable). Never silent truncation.

### Modelling Quality handling
- Surface prominently on the Lab leaderboard row with a colored badge (per INGEST-10).
- Tournament-mode floor configurable via Figment config (default 90% per Phase 0 lock); reports below floor get a "Lab-only" badge — not rejected, just badged for transparency. Phase 2's tournament engine will reject these from Tournament submissions.
- < 25% modelling quality (the synthetic-tick failure mode from PITFALLS.md) shows a stronger warning: "synthetic ticks — backtest may be fiction."

### Optimization vs single-run separation
- **Detect at parse time** via report header — Strategy Tester writes different markers for optimization runs vs single backtests.
- Optimization reports route to a separate `optimization_runs` table (NEW migration in Phase 1). Single runs go into `backtest_runs` (the placeholder table from Plan 00-05's migration; Phase 1 finalizes its schema and removes the `placeholder_` prefix).
- Optimization view is a Phase 2/4 deliverable. Phase 1 just *detects + stores them differently*; UI surfaces "N parameter sets" badge on the Lab row but doesn't render the parameter table.

### Embedded GIF handling
- Strip GIF chart images entirely from the parsed payload — they're ~80% of report file size and we don't render them. The trade list and equity curve we reconstruct ourselves are higher-fidelity than the GIF anyway.
- Strip BEFORE parsing the HTML body to keep memory low on big reports.

### Trade list rendering
- Virtualized list via `@tanstack/react-virtual` (or the next-gen equivalent — defer to Phase 1 plan-phase research for current-2026 best). Some backtests have 50k+ trades; rendering all DOM nodes is dead UX.
- Default sort: chronological. Click column header to re-sort. No filtering UI in Phase 1 — defer to Phase 2 leaderboard work.

### Equity curve display
- Same screen as trade list (single window per CONTEXT). Top half: summary metrics + equity curve. Bottom half: trade list (collapsible). User can full-screen the equity curve via a toggle.
- Lightweight Charts (TradingView, ~45KB canvas) for the curve. LTTB downsample to ~500 points for series > 500 entries; binary IPC for payloads > 100KB. (Established in Plan 00-01's UI-04 prep.)

### Equity curve reconstruction
- Compute pre-trade and post-trade balance points from the trade list (per INGEST-05). Don't trust the GIF chart's resolution.
- Mark drawdown peaks/troughs visibly so the user immediately sees worst-case behavior.

### Validation strictness
- **Fail loud**, not warn-and-continue (matches Phase 0's "never silent truncation" rule).
- Errors surface as actionable Tauri events to the UI with: file path, parser stage that failed, what was expected, what was found, suggested fix if known.
- Rejected reports are NOT stored to DB — they appear briefly in a "Failed Imports" toast/log and disappear unless the user explicitly retries.

### Claude's Discretion
- Exact Lab leaderboard column ordering and density (within Phalanx visual identity)
- Specific Tauri event names + payload shapes
- Internal Rust module boundaries within `phalanx-mt4-parser` (planner picks)
- LTTB downsample threshold tuning (500 is starting estimate)
- Cargo dep version specifics for any newcomer crates beyond the locked stack
- Whether the trade-count validation error includes a "first 5 lines that didn't match" preview (nice-to-have)

</decisions>

<specifics>
## Specific Ideas

- **Broker fixture acquisition strategy** — Phase 1's exit gate requires ≥5 broker `.htm` fixtures including ≥1 EU decimal-comma and ≥1 with non-Latin column headers. Sourcing strategy is itself a deliverable: collect from public sample reports / community / synthetic-but-realistic generated data. Document where each fixture came from in `phalanx/src-tauri/crates/phalanx-mt4-parser/tests/fixtures/README.md`.
- **Snapshot tests are the gate** — `insta` (already in CI from Plan 00-01) snapshots the parsed `BacktestReport` struct for each fixture. Any parser drift caught by snapshot diff in CI.
- The Lab leaderboard row should look like the prototype's Leaderboard row (visual identity locked) — but for now Phase 1 only populates one row at a time. Multi-row sorting comes in Phase 2 or 4.

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets (from Phase 0)
- `phalanx-mt4-parser` crate stub: `phalanx/src-tauri/crates/phalanx-mt4-parser/` — empty `lib.rs`, ready for the parser implementation
- `phalanx-domain` crate: holds shared types — `BacktestReport`, `Trade`, `EquityPoint`, etc. should live here so parser + future scoring crate share them
- `AppState { db, config, _log_guard }` accessible from any Tauri command via `State<AppState>`
- `compliance_log` table for any compliance-relevant events (probably none in Phase 1; reserved for Phases 4/5)
- `placeholder_backtest_runs` table from Plan 00-05's migration `20260420010000_placeholder_runs.sql` — Phase 1 finalizes this into the real `backtest_runs` table via a NEW migration (forward-only; never edit prior migrations)
- Tauri-specta typed IPC: every new command exported through `commands` module, regenerated bindings.ts via `pnpm bindings`
- Lightweight Charts already wired in Plan 00-01 (or queued) — Phase 1 adds the equity curve view consuming it
- Sample `.htm` fixture at `phalanx/sample-fixtures/icmarkets-xauusd-2024-12.htm` — bundled, importable; serves as the seed test for the parser

### Established Patterns (locked in by Phase 0)
- Pure-domain crates contain logic only, no I/O. Tauri service layer in `src-tauri/src/services/` owns I/O.
- Forward-only migrations under `src-tauri/migrations/`, timestamped, never edit retroactively
- Errors via `AppError` with `#[from]` variants
- `tracing` for logs, `Figment` for config, atomic git commits per task
- COMPL-03: no `Live` variant anywhere; the parser doesn't touch demo/live distinction (it's just data ingest), so this isn't a concern but stays a CI invariant

### Integration Points
- New migration: `phalanx/src-tauri/migrations/20260420020000_backtest_runs.sql` (replaces placeholder)
- New repository module: `phalanx/src-tauri/crates/phalanx-repository/src/backtest_runs.rs`
- New parser crate fully populated: `phalanx-mt4-parser/src/{lib, parser, locale, encoding, builds}.rs` + `tests/{snapshot, properties}.rs`
- New Tauri command: `commands::ingest_report(file_path: String) -> Result<BacktestReport, AppError>`
- New frontend route in `src/lab/` (replaces `MainAppShell` placeholder content): drop zone, leaderboard, detail panel
- Add `phalanx/src-tauri/crates/phalanx-mt4-parser/tests/fixtures/` directory with ≥5 broker .htm files

</code_context>

<expert_review>
## Expert Roundtable Review

Skipped — autopilot mid-run cannot run interactive roundtable. Decisions are tentative; user reviews via REVIEW queue.

</expert_review>

<deferred>
## Deferred Ideas

- Multi-file directory ingest → Phase 4 BATCH-03
- Filtering / faceted search of imported reports → Phase 4 leaderboard
- Optimization parameter table rendering → Phase 2 or 4
- Equity curve overlay-comparison across reports → Phase 4 trader detail
- Re-import / replace existing report → Phase 1.x quality-of-life if needed
- Bulk-delete imported reports → Settings, Phase 1.x or later

</deferred>

---

*Phase: 01-mt4-htm-ingestion-vertical-slice*
*Context gathered: 2026-04-20 (autopilot tentative)*
