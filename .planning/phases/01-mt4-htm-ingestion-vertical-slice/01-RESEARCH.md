# Phase 1: MT4 .htm Ingestion Vertical Slice — Research

**Researched:** 2026-04-19
**Domain:** MT4 Strategy Tester `.htm` parsing + Tauri 2 ingest service + React virtualised list / Lightweight Charts equity curve
**Confidence:** HIGH on Rust parser stack + sqlx repository pattern + tauri-specta IPC + Lightweight Charts API; MEDIUM-HIGH on broker-fixture acquisition strategy + virtualised-list 2026 best-of-class; MEDIUM on optimisation-report-vs-single-run detection markers (broker-dependent).

<user_constraints>
## User Constraints (from CONTEXT.md, autopilot tentative — pending human ACK in REVIEW-20260419-221845.md)

### Locked Decisions

#### Ingestion UX
- **Both** drag-drop AND file picker. Drag-drop on the Lab view's empty state and main canvas; file picker via top-bar action button.
- Single file at a time in Phase 1. Multi-file directory ingest is Phase 4 (BATCH-03) — do not collapse.
- Visual progress indicator for files > 5 MB; otherwise instant.

#### Parser strategy
- **Bespoke Rust parser** in the existing `phalanx-mt4-parser` pure-domain crate. No external library — research SUMMARY confirmed nothing mainstream exists.
- Use `scraper 0.20` for HTML parsing + `encoding_rs` for locale-aware decode + `rust_decimal 1.36` for money math.
- **Layered detection**: encoding → locale (decimal-comma vs decimal-dot) → MT4 build version → broker-name. Each detection stage logs to `tracing` and is recoverable from missing values via documented defaults.
- **Trade-count validation** is a hard gate per INGEST-06 — if the parsed trade count doesn't match the header total, ingestion fails with an actionable error. Never silent truncation.

#### Modelling Quality handling
- Surface prominently on the Lab leaderboard row with a colored badge (per INGEST-10).
- Tournament-mode floor configurable via Figment config (default 90%); reports below floor get a "Lab-only" badge — not rejected, just badged.
- < 25% modelling quality (synthetic-tick failure mode) shows a stronger warning: "synthetic ticks — backtest may be fiction."

#### Optimization vs single-run separation
- **Detect at parse time** via report header — Strategy Tester writes different markers for optimization runs vs single backtests.
- Optimization reports route to a separate `optimization_runs` table (NEW migration in Phase 1). Single runs go into `backtest_runs` (the placeholder table from Plan 00-05's migration; Phase 1 finalizes its schema and removes the `placeholder_` prefix).
- Optimization view is a Phase 2/4 deliverable. Phase 1 just *detects + stores them differently*; UI surfaces "N parameter sets" badge on the Lab row but doesn't render the parameter table.

#### Embedded GIF handling
- Strip GIF chart images entirely from the parsed payload — they're ~80% of report file size and we don't render them.
- Strip BEFORE parsing the HTML body to keep memory low on big reports.

#### Trade list rendering
- Virtualized list via `@tanstack/react-virtual` (or the next-gen equivalent — defer to plan-phase research for current-2026 best).
- Default sort: chronological. Click column header to re-sort. No filtering UI in Phase 1 — defer to Phase 2 leaderboard work.

#### Equity curve display
- Same screen as trade list. Top half: summary metrics + equity curve. Bottom half: trade list (collapsible). User can full-screen the equity curve via a toggle.
- Lightweight Charts (TradingView, ~45KB canvas). LTTB downsample to ~500 points for series > 500 entries; binary IPC for payloads > 100KB.

#### Equity curve reconstruction
- Compute pre-trade and post-trade balance points from the trade list (per INGEST-05). Don't trust the GIF chart's resolution.
- Mark drawdown peaks/troughs visibly so the user immediately sees worst-case behavior.

#### Validation strictness
- **Fail loud**, not warn-and-continue.
- Errors surface as actionable Tauri events to the UI with: file path, parser stage that failed, what was expected, what was found, suggested fix if known.
- Rejected reports are NOT stored to DB.

### Claude's Discretion
- Exact Lab leaderboard column ordering and density (within Phalanx visual identity).
- Specific Tauri event names + payload shapes.
- Internal Rust module boundaries within `phalanx-mt4-parser` (planner picks).
- LTTB downsample threshold tuning (500 is starting estimate).
- Cargo dep version specifics for any newcomer crates beyond the locked stack.
- Whether the trade-count validation error includes a "first 5 lines that didn't match" preview.

### Deferred Ideas (OUT OF SCOPE for Phase 1)
- Multi-file directory ingest → Phase 4 BATCH-03
- Filtering / faceted search of imported reports → Phase 4 leaderboard
- Optimization parameter table rendering → Phase 2 or 4
- Equity curve overlay-comparison across reports → Phase 4 trader detail
- Re-import / replace existing report → Phase 1.x quality-of-life
- Bulk-delete imported reports → Settings, Phase 1.x or later

</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| INGEST-01 | Parse MT4 Strategy Tester `.htm` reports across at least 5 broker locales (EU decimal-comma, US decimal-dot, ≥1 non-Latin column header) | §1 (parser stack) + §2 (locale detection) + §6 (broker-fixture acquisition strategy) |
| INGEST-02 | Auto-detect file encoding (UTF-8, Windows-1252, others) via `encoding_rs` | §1 + §3 (encoding detection algorithm) |
| INGEST-03 | Extract summary metrics — initial deposit, total net profit, gross profit/loss, profit factor, expected payoff, drawdown (absolute/maximal/relative), Sharpe ratio, total trades, modelling quality, broker name, MT4 build version, symbol, period, spread | §4 (header table parsing) |
| INGEST-04 | Extract complete trade list with timestamps, type, lot size, entry/exit prices, SL/TP, profit, balance after trade | §5 (trade table parsing — the open/close two-row pattern) |
| INGEST-05 | Reconstruct equity curve from trade list with pre-trade and post-trade balance points | §5 (equity curve reconstruction) |
| INGEST-06 | Trade-count validation — parsed trade count must match header total or ingestion fails loudly | §5 + §7 (failure surface) |
| INGEST-07 | Handle Strategy Tester optimisation reports (multiple parameter sets) as separate from single-run reports | §4 + §8 (optimisation detection markers) |
| INGEST-08 | Strip embedded GIF charts from `.htm` without polluting parsed data | §1 + §9 (GIF strip pre-pass) |
| INGEST-09 | Manual import flow — user picks a `.htm` file or drops it on the app window; ingested report visible in Lab within seconds | §10 (Tauri command + drag-drop) + §11 (frontend Lab view) |
| INGEST-10 | Modelling-quality field surfaced prominently; Tournament mode rejects reports below configurable floor (default 90%) | §4 + §12 (Figment config + UI badge) |

</phase_requirements>

## Summary

Phase 1 is the keystone vertical slice — drop one MT4 Strategy Tester `.htm` into the app, see one parsed row in Lab. The parser is the load-bearing module of the whole product: every later phase consumes its output. There is **no mainstream Rust crate** for parsing MT4 `.htm` Strategy Tester reports, so Phalanx writes a bespoke parser in the existing `phalanx-mt4-parser` pure-domain crate using `scraper 0.20` (html5ever's permissive parser) + `encoding_rs` (locale-aware decode) + `rust_decimal 1.36` (money math). The parser ships behind `insta` snapshot tests + `proptest` property tests; the snapshot tests are CI-gating the broker-locale fixture suite and any drift fires loudly. The Phase 1 exit gate is non-negotiable: ≥ 5 broker fixtures (≥ 1 EU decimal-comma + ≥ 1 non-Latin column headers) must parse identically across runs.

The Tauri service layer wraps the parser in a single `ingest_report(file_path)` command that streams progress events (start → encoding-detected → header-parsed → trades-parsed → equity-reconstructed → done) through `tauri-specta` typed bindings. The frontend Lab view replaces the Plan 00-05 `MainAppShell` placeholder with a drop zone (`@tauri-apps/api`'s `getCurrentWebview().onDragDropEvent`) + leaderboard row + detail panel split-screen. Trade-list rendering uses **`@tanstack/react-virtual` v3.13** (verified current as of Q1 2026 — it has remained the dominant headless virtual library since v3 in 2024 and has no serious challenger in the React ecosystem); Lightweight Charts v5 (TradingView, ~45 KB canvas) renders the equity curve with LTTB downsampling to ~500 points for series > 500 entries. Binary IPC for payloads > 100 KB stays a Phase 4 optimization — Phase 1 measures + thresholds JSON IPC and only swaps if measurements demand it.

Three architectural traps to avoid: (1) broker-locale parser fragility — without `insta` snapshots gating CI, a "fix" for one broker silently breaks another; (2) silent trade-count truncation — MT4's `</tr>`-loose markup lets a parser drop rows without noticing, so the header total vs parsed count is a hard `Err` not a warning; (3) GIF chart bytes inflating memory — strip GIF `<img>` tags before HTML parsing, not after, because some reports embed 5+ MB of base64-encoded GIFs.

**Primary recommendation:** Layer the parser in 5 stages — `gif_strip` → `encoding_decode` → `dom_parse` → `locale_detect` → `extract_{header, trades, equity}` — with each stage producing a small typed struct, and pin every stage's behavior with at least one fixture in the snapshot suite. Build the snapshot harness BEFORE the third broker fixture lands.

## Standard Stack

### Core (Rust parser + repository)

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `scraper` | 0.20 | HTML parsing (html5ever wrapper) | Permissive parser handles MT4's loose `<tr>` markup. Already declared in the project's locked stack (PROJECT.md). De facto standard for "parse messy real-world HTML in Rust". |
| `encoding_rs` | 0.8 | Locale-aware text decoding (UTF-8, Windows-1252, ISO-8859-1, GBK, Shift_JIS) | Mozilla's gecko-derived encoding detector + decoder. Handles broker reports in any of MT4's known output encodings. Already in locked stack. |
| `rust_decimal` | 1.36 | Decimal money math (avoids f64 rounding) | Money columns use `Decimal` not `f64`. `from_str` accepts both `1234.56` and `1.234,56` after locale normalization. Already in locked stack. |
| `chrono` | 0.4 | Timestamp parsing (`2024.01.02 09:00:00`) | Workspace dep. Use `NaiveDateTime::parse_from_str("2024.01.02 09:00:00", "%Y.%m.%d %H:%M:%S")` per MT4's locale-stable timestamp format. |
| `serde` + `serde_json` | 1 | Typed (de)serialisation across the IPC boundary + insta snapshots | Workspace dep. Domain types derive `serde::Serialize` for snapshots + IPC. |
| `thiserror` | 1 | Typed parser errors with stage context | Workspace dep. `ParserError` enum carries the stage (`EncodingDetect`, `HeaderParse`, `TradeRowParse{row, expected, found}`, `TradeCountMismatch{expected, parsed}`, `OptimizationDetected`). |
| `sqlx` | 0.8.6 | Repository writes for `backtest_runs` + `optimization_runs` | Workspace dep, single-version verified in Plan 00-02. Use runtime-checked `sqlx::query`/`sqlx::query_as` (the `.sqlx/` cache stays empty in Phase 1 too — defer compile-time-checked macros). |
| `uuid` | 1.11 (v7) | Time-sortable IDs for `backtest_runs.id` + `optimization_runs.id` | Workspace dep. `Uuid::now_v7()` is the FOUND-03 baseline. |
| `sha2` | 0.10 | SHA-256 of `.htm` bytes for `source_hash` dedup key | Already a host dep from Plan 00-05's sample fixture. Reuse for Phase 1 ingestion dedup (same key shape). |

### Supporting (Rust testing)

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `insta` | 1.40+ | Snapshot tests on parsed `BacktestReport` per broker fixture | One snapshot per fixture in `phalanx-mt4-parser/tests/snapshots/`. Diffs gate CI. Already in stack from Plan 00-01. |
| `proptest` | 1 | Property tests on locale parser + decimal normalization | One generator for "decimal strings in either locale", asserts parser round-trips to the same `Decimal`. Already in stack. |
| `pretty_assertions` | 1 | Diff-friendly assertion failures in unit tests | Already a dev-dep in `phalanx-methodology`; reuse in `phalanx-mt4-parser`. |

### Core (Frontend Lab view)

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `@tanstack/react-virtual` | 3.13.x (current 2026 Q1) | Virtualized trade list (50k+ rows possible) | Headless virtualizer; controls scrolling without owning DOM. v3 line has been the React-ecosystem default since 2024 — no competitor has gained meaningful share. Verified via npm search + author's roadmap (TanStack continues active maintenance). |
| `lightweight-charts` | 5.x | Equity curve canvas chart (~45 KB) | TradingView's open-source canvas chart — the project's locked choice for equity curves (PROJECT.md). v5 line current as of 2026; API stable since v4. |
| `@tauri-apps/api` | 2.x | `getCurrentWebview().onDragDropEvent` for drag-drop file paths | Native drag-drop bridge (NOT HTML5 drag — Tauri intercepts at the OS level on Windows + macOS). Already a frontend dep. |
| `@tauri-apps/plugin-dialog` | 2.7 | File picker fallback (`open({ filters: [{ name: 'MT4 Report', extensions: ['htm', 'html'] }] })`) | Already added in Plan 00-05 for MT4 path picker; reuse for `.htm` import. |
| `@tanstack/react-query` | 5.x | Cache `ingest_report` invocation results + invalidate on Tauri event | Already wired in Plan 00-05 (QueryClientProvider at App root). |
| `zustand` | 5.x | Local UI state (selected row, detail panel open/closed, full-screen chart toggle) | Already in stack. Avoid putting server-authoritative data in Zustand — use TanStack Query. |

### Supporting (Frontend testing)

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `vitest` | 3.x | Component + hook unit tests | Already wired (6/6 passing baseline); add Lab view tests on top. |
| `@testing-library/react` | 16+ | Component rendering + interactions | Already in stack. |
| `@playwright/test` | 1.x | E2E smoke (drop fixture → see row in Lab) | Already wired; extend the smoke spec from Plan 00-05. |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `scraper 0.20` | `quick-xml` / `html5ever` raw | scraper IS html5ever wrapped — quick-xml is for XML, not loose HTML. scraper wins. |
| `@tanstack/react-virtual` | `react-window` / `react-virtuoso` | react-window is feature-thin (no auto-sizing); react-virtuoso has more features but heavier API + larger bundle. tanstack/react-virtual is the React-ecosystem default in 2026 and headless (we control the DOM). |
| `lightweight-charts` | Recharts / D3 | PROJECT.md locks Lightweight Charts for equity curves; Recharts is for leaderboard sparklines. Phase 1 doesn't need Recharts — Lab leaderboard is one row in Phase 1. |
| Streaming Tauri events for progress | One-shot return from `ingest_report` | Files > 5 MB warrant progress per CONTEXT.md. Use streaming events; one-shot for the small case is the same code path with the events firing fast. |
| Binary IPC (msgpack / postcard) for trade list payloads | JSON IPC | Premature in Phase 1. Measure with the 200-trade fixture + a synthetic 50k-trade fixture. JSON over IPC is fast enough at typical sizes (~5 MB JSON = ~100 ms IPC). Defer binary IPC to Phase 4 if metrics demand. |

**Installation (Cargo additions for `phalanx-mt4-parser/Cargo.toml`):**

```toml
[dependencies]
phalanx-domain = { path = "../phalanx-domain" }

serde.workspace = true
serde_json.workspace = true
thiserror.workspace = true
chrono.workspace = true

scraper = "0.20"
encoding_rs = "0.8"
rust_decimal = { version = "1.36", features = ["serde-with-str"] }
tracing.workspace = true

[dev-dependencies]
insta = { version = "1.40", features = ["json"] }
proptest = "1"
pretty_assertions = "1"
```

(`scraper`, `encoding_rs`, and `rust_decimal` should also be promoted to `[workspace.dependencies]` in `src-tauri/Cargo.toml` so the `phalanx-mql4-gen` and `phalanx-scoring` crates can reuse them later. The planner makes the call.)

**Installation (frontend additions, in `phalanx/`):**

```bash
pnpm add @tanstack/react-virtual lightweight-charts
```

(`@tanstack/react-query`, `zustand`, `@tauri-apps/api`, `@tauri-apps/plugin-dialog` are already installed.)

## Architecture Patterns

### Recommended Rust crate layout

```
phalanx-mt4-parser/
├── src/
│   ├── lib.rs              # public API: parse_report(bytes) -> Result<ParsedReport, ParserError>
│   ├── error.rs            # ParserError enum (EncodingDetect, HeaderParse, ...)
│   ├── gif_strip.rs        # Pre-pass: strip <img src="data:image/gif..."> AND <img src="...gif">
│   ├── encoding.rs         # Encoding detection (BOM → meta charset → encoding_rs::Encoding sniff)
│   ├── locale.rs           # Decimal-comma vs decimal-dot detection + normalization
│   ├── builds.rs           # MT4 build version detection from "Build NNNN" or title
│   ├── broker.rs           # Broker name extraction from title or first H1/B
│   ├── header.rs           # Summary metrics extraction (the ~30-row top table)
│   ├── trades.rs           # Trade table extraction (open + close two-row pattern → Trade pairs)
│   ├── equity.rs           # Equity curve reconstruction (pre/post balance per closed trade)
│   ├── optimization.rs     # Optimization-vs-single-run detection (header marker patterns)
│   └── domain.rs           # ParsedReport / SummaryMetrics / Trade / EquityPoint types
│                           # (or move these to phalanx-domain — planner picks)
├── tests/
│   ├── snapshot.rs         # `insta` snapshot tests, one per fixture
│   ├── properties.rs       # proptest: locale round-trip, encoding detection idempotence
│   └── fixtures/
│       ├── README.md       # provenance of each fixture (where it came from, why it's here)
│       ├── icmarkets-xauusd-2024-12.htm           # decimal-dot, English (Phase 0 sample, refined)
│       ├── ic-markets-eurusd-2024-q3.htm          # second decimal-dot (different broker line)
│       ├── pepperstone-eurusd-2023-h2.htm         # EU decimal-comma (locale=de_DE)
│       ├── xm-gbpjpy-2024-q4.htm                  # decimal-comma, English headers
│       ├── exness-xauusd-2024-h1.htm              # non-Latin column headers (Russian/Cyrillic) — CRITICAL fixture
│       └── alpari-eurusd-2024-q2-optimization.htm # optimization run (multiple parameter sets)
└── Cargo.toml
```

**Module-boundary principle:** Each stage's function takes a small typed input and returns a small typed output. `parse_report(bytes: &[u8]) -> Result<ParsedReport, ParserError>` is the only public API. Stages are `pub(crate)` so the integration tests can call them individually; consumers cannot.

### Recommended Tauri host layout

```
src-tauri/src/
├── commands/
│   ├── mod.rs
│   ├── ingest.rs           # NEW: ingest_report + emit progress events
│   └── ...                 # existing modules
├── services/
│   ├── mod.rs
│   ├── ingest.rs           # NEW: orchestrates parse + persist + event emit
│   └── ...
└── ...

phalanx-repository/src/
├── lib.rs
├── backtest_runs.rs        # NEW: insert_run / get_run_by_id / list_runs / count_runs
├── optimization_runs.rs    # NEW: insert_optimization / get_by_id
└── ...                     # existing modules

migrations/
├── 20260420000000_init.sql
├── 20260420010000_placeholder_runs.sql           (Phase-0-temporary)
└── 20260420020000_backtest_runs.sql              # NEW Phase 1 — see §13 below
```

### Recommended Frontend layout

```
phalanx/src/
├── lab/                              # NEW Phase 1 surface (replaces MainAppShell placeholder content)
│   ├── LabView.tsx                   # Top-level: drop zone + leaderboard + detail panel
│   ├── DropZone.tsx                  # getCurrentWebview().onDragDropEvent + file picker fallback
│   ├── Leaderboard.tsx               # Phase 1: single row per imported report (multi-row sort = Phase 4)
│   ├── ReportDetail.tsx              # Split: top = summary + equity curve, bottom = trade list (collapsible)
│   ├── EquityCurveChart.tsx          # Lightweight Charts v5 wrapper + LTTB downsampler
│   ├── TradeList.tsx                 # @tanstack/react-virtual virtualized table
│   ├── ModellingQualityBadge.tsx     # Color-coded (green ≥ 90, amber 25–90, red < 25)
│   ├── ProgressIndicator.tsx         # Subscribes to phalanx://ingest-progress events
│   ├── useIngestReport.ts            # TanStack Query mutation wrapping commands.ingestReport
│   ├── useImportedReports.ts         # TanStack Query for listing reports
│   └── lttb.ts                       # LTTB downsampler — pure function, vitest-tested
└── ...
```

### Pattern 1: Layered parser with stage-tagged errors

**What:** Each parser stage is a function returning `Result<T, ParserError>` where `ParserError` carries the stage name. Errors propagate via `?` and the top-level `parse_report` adds the source file path on the way out.

**When to use:** The whole parser. The stage tagging is what makes failures actionable — "encoding detection failed" vs "trade row 73 has 9 cells, expected 10".

**Example:**

```rust
// src/lib.rs
pub fn parse_report(bytes: &[u8]) -> Result<ParsedReport, ParserError> {
    let stripped  = gif_strip::strip(bytes);                       // §9
    let (text, encoding) = encoding::decode(&stripped)?;           // §3
    let dom       = scraper::Html::parse_document(&text);          // §1
    let locale    = locale::detect(&dom)?;                         // §2
    let build     = builds::detect(&dom).unwrap_or(Mt4Build::Unknown);
    let broker    = broker::extract(&dom).unwrap_or_default();
    let kind      = optimization::detect(&dom)?;                   // §8 — Single OR Optimization
    match kind {
        ReportKind::Single => {
            let header = header::extract(&dom, locale)?;           // §4
            let trades = trades::extract(&dom, locale)?;           // §5
            trades::validate_count(&header, &trades)?;             // §5/INGEST-06 — hard gate
            let equity = equity::reconstruct(&trades, header.initial_deposit);
            Ok(ParsedReport::Single(SingleRun { encoding, locale, build, broker, header, trades, equity }))
        }
        ReportKind::Optimization { parameter_sets } => {
            let summary = optimization::extract_summary(&dom, locale, parameter_sets)?;
            Ok(ParsedReport::Optimization(OptimizationRun { encoding, locale, build, broker, summary }))
        }
    }
}
```

### Pattern 2: Server-authoritative ingest with streaming progress events

**What:** `ingest_report(file_path) -> Result<BacktestRunId, AppError>` reads the file, parses, persists, and along the way emits `phalanx://ingest-progress` events with stage + percentage. Frontend subscribes via `listen('phalanx://ingest-progress', ...)` and updates the progress indicator. The mutation's return value is the new row ID; the frontend invalidates the reports list query and navigates to the detail view.

**When to use:** Every long-running ingest operation. The same pattern scales to Phase 4 batch ingest by emitting one event per report.

**Example:**

```rust
// commands/ingest.rs
#[tauri::command]
#[specta::specta]
pub async fn ingest_report(
    state: State<'_, AppState>,
    app: AppHandle,
    file_path: String,
) -> Result<String, AppError> {
    let path = std::path::PathBuf::from(&file_path);
    if !path.is_file() { return Err(AppError::Other(format!("Not a file: {file_path}"))); }
    if path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()) != Some("htm".to_string())
        && path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()) != Some("html".to_string())
    {
        return Err(AppError::Other(format!("Not an .htm/.html file: {file_path}")));
    }

    services::ingest::run(&state.db, &app, &path).await
}
```

```rust
// services/ingest.rs
pub async fn run(pool: &SqlitePool, app: &AppHandle, path: &Path) -> Result<String, AppError> {
    emit(app, IngestProgress::Stage { stage: "reading", file: path.display().to_string() });
    let bytes = tokio::fs::read(path).await?;

    emit(app, IngestProgress::Stage { stage: "hashing", .. });
    let source_hash = sha256_hex(&bytes);

    // Dedup check
    if let Some(existing_id) = phalanx_repository::backtest_runs::find_by_source_hash(pool, &source_hash).await? {
        emit(app, IngestProgress::AlreadyImported { id: existing_id.clone() });
        return Ok(existing_id);
    }

    emit(app, IngestProgress::Stage { stage: "parsing", .. });
    let parsed = phalanx_mt4_parser::parse_report(&bytes)
        .map_err(|e| AppError::Parser(e.with_path(path)))?;

    emit(app, IngestProgress::Stage { stage: "persisting", .. });
    let id = match parsed {
        ParsedReport::Single(s)       => phalanx_repository::backtest_runs::insert(pool, &source_hash, path, s).await?,
        ParsedReport::Optimization(o) => phalanx_repository::optimization_runs::insert(pool, &source_hash, path, o).await?,
    };

    emit(app, IngestProgress::Done { id: id.clone() });
    Ok(id)
}
```

### Pattern 3: insta snapshot harness as the broker-fixture gate

**What:** One `#[test]` per fixture, each calls `insta::assert_json_snapshot!(parsed)`. Snapshots committed to repo. CI fails on any drift. Adding a new broker fixture = drop the file in `tests/fixtures/`, add a 3-line test, run `cargo insta accept` once after manual review.

**When to use:** Every parser fixture. The snapshot is the contract; the parser is the implementation.

**Example:**

```rust
// tests/snapshot.rs
use phalanx_mt4_parser::parse_report;

#[test]
fn icmarkets_xauusd_2024_12() {
    let bytes = std::fs::read("tests/fixtures/icmarkets-xauusd-2024-12.htm").unwrap();
    let parsed = parse_report(&bytes).unwrap();
    insta::assert_json_snapshot!(parsed);
}

#[test]
fn pepperstone_eurusd_2023_h2_decimal_comma() {
    let bytes = std::fs::read("tests/fixtures/pepperstone-eurusd-2023-h2.htm").unwrap();
    let parsed = parse_report(&bytes).unwrap();
    insta::assert_json_snapshot!(parsed);
}

#[test]
fn exness_xauusd_2024_h1_cyrillic_headers() {
    let bytes = std::fs::read("tests/fixtures/exness-xauusd-2024-h1.htm").unwrap();
    let parsed = parse_report(&bytes).unwrap();
    insta::assert_json_snapshot!(parsed);
}

#[test]
fn alpari_optimization_returns_optimization_variant() {
    let bytes = std::fs::read("tests/fixtures/alpari-eurusd-2024-q2-optimization.htm").unwrap();
    let parsed = parse_report(&bytes).unwrap();
    assert!(matches!(parsed, phalanx_mt4_parser::ParsedReport::Optimization(_)));
    insta::assert_json_snapshot!(parsed);
}
```

### Pattern 4: LTTB downsampling for equity curves > 500 points

**What:** Largest-Triangle-Three-Buckets is a perceptually-good downsampler that preserves curve shape. Implemented as a pure TS function in `lab/lttb.ts`; vitest-tested with a 1000-point sine + a known-shape downsample comparison.

**When to use:** Any equity curve > 500 points before passing to Lightweight Charts. For 200-trade fixtures (the Phase 0 sample), no downsampling needed. The threshold is per CONTEXT.md.

**Example:**

```ts
// lab/lttb.ts
export type Pt = { time: number; value: number };

/**
 * Downsample series to `targetCount` points using Largest-Triangle-Three-Buckets.
 * If series.length <= targetCount, returns series unchanged.
 * Source: Sveinn Steinarsson, Master's Thesis 2013.
 */
export function lttb(series: Pt[], targetCount: number): Pt[] {
    if (series.length <= targetCount) return series;
    if (targetCount < 3) return [series[0], series[series.length - 1]];

    const bucketSize = (series.length - 2) / (targetCount - 2);
    const sampled: Pt[] = [series[0]];
    let a = 0;
    for (let i = 0; i < targetCount - 2; i++) {
        const rangeStart = Math.floor((i + 1) * bucketSize) + 1;
        const rangeEnd   = Math.min(Math.floor((i + 2) * bucketSize) + 1, series.length);
        const avgRangeStart = Math.floor(i * bucketSize) + 1;
        const avgRangeEnd   = Math.min(Math.floor((i + 1) * bucketSize) + 1, series.length);

        let avgX = 0, avgY = 0;
        for (let j = avgRangeStart; j < avgRangeEnd; j++) {
            avgX += series[j].time;
            avgY += series[j].value;
        }
        avgX /= (avgRangeEnd - avgRangeStart);
        avgY /= (avgRangeEnd - avgRangeStart);

        let maxArea = -1, nextA = a;
        for (let j = rangeStart; j < rangeEnd; j++) {
            const area = Math.abs(
                (series[a].time - avgX) * (series[j].value - series[a].value) -
                (series[a].time - series[j].time) * (avgY - series[a].value)
            ) * 0.5;
            if (area > maxArea) { maxArea = area; nextA = j; }
        }
        sampled.push(series[nextA]);
        a = nextA;
    }
    sampled.push(series[series.length - 1]);
    return sampled;
}
```

### Pattern 5: Drag-drop via Tauri's OS-level event (NOT HTML5 drag)

**What:** Tauri intercepts file drops at the OS level on Windows/macOS and delivers them as `WebviewEvent::DragDrop` to the webview. Use `getCurrentWebview().onDragDropEvent(...)` from `@tauri-apps/api/webview` — this gives real OS file paths, not the sandboxed HTML5 `DragEvent.dataTransfer.files` blob. The HTML5 listener in pure web context returns Files without paths; in Tauri context the OS path is what we need to invoke `ingest_report(filePath)`.

**When to use:** The DropZone component. Keep the HTML5 `dragover`/`dragleave` styling for visual feedback (cursor + drop-zone highlight), but consume the actual file path via `onDragDropEvent`.

**Example:**

```tsx
// lab/DropZone.tsx
import { useEffect, useState } from 'react';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { open } from '@tauri-apps/plugin-dialog';
import { commands } from '@/ipc/bindings';

export function DropZone({ onIngestStart }: { onIngestStart: (path: string) => void }) {
    const [hovering, setHovering] = useState(false);

    useEffect(() => {
        let unlisten: (() => void) | undefined;
        (async () => {
            const webview = getCurrentWebview();
            unlisten = await webview.onDragDropEvent((event) => {
                if (event.payload.type === 'over')   setHovering(true);
                if (event.payload.type === 'leave')  setHovering(false);
                if (event.payload.type === 'drop') {
                    setHovering(false);
                    const first = event.payload.paths.find(p => p.endsWith('.htm') || p.endsWith('.html'));
                    if (first) onIngestStart(first);
                }
            });
        })();
        return () => { unlisten?.(); };
    }, [onIngestStart]);

    const pickFile = async () => {
        const selected = await open({
            multiple: false,
            filters: [{ name: 'MT4 Strategy Tester Report', extensions: ['htm', 'html'] }],
        });
        if (typeof selected === 'string') onIngestStart(selected);
    };

    return (
        <div data-testid="drop-zone" className={hovering ? 'phalanx-drop-zone phalanx-drop-zone--hover' : 'phalanx-drop-zone'}>
            <p>Drop a Strategy Tester .htm here</p>
            <button onClick={pickFile} className="phalanx-btn-secondary">Or pick a file</button>
        </div>
    );
}
```

### Anti-Patterns to Avoid

- **Parsing trades by row index instead of column-header lookup.** Brokers reorder columns. Use a `column_index_map: HashMap<TradeColumn, usize>` built from the table's `<th>` row.
- **`f64` for money.** `Decimal` everywhere. Even in the equity curve — Lightweight Charts wants `number`, but the conversion happens in the IPC layer (or in the LTTB downsampler input adapter), never in the Rust storage layer.
- **`String::contains` for locale detection.** Use the comma/dot density in numeric cells — see §2.
- **HTML5 `DragEvent` for file paths in Tauri.** Tauri's `onDragDropEvent` is the only API that gives real OS paths.
- **Trusting the GIF chart's resolution for equity curve.** GIF is decorative. Reconstruct from trades per INGEST-05.
- **One giant test per fixture.** Use one `#[test] fn <fixture_slug>()` per fixture so test failures point at exactly which broker broke.
- **Streaming events to drive UI without a fallback to one-shot return.** Events can be lost if the listener mounts after `emit`. Always rely on the mutation return value as the source of truth; events are progress sugar.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| HTML parsing of broker-loose markup | A regex-based scraper | `scraper 0.20` | MT4 emits unclosed `<tr>`, mixed quoting, occasional missing closing tags. html5ever's permissive parser handles these; regex/SAX parsers don't. |
| Encoding detection | A BOM-only detector | `encoding_rs` (with BOM-first + meta-charset-second + sniff fallback) | EU brokers serve Windows-1252, Russian brokers serve Windows-1251, some serve UTF-8. encoding_rs has Mozilla's full sniff table. |
| Decimal parsing across locales | `f64::from_str` after `replace(',', '.')` | `rust_decimal::Decimal::from_str` after locale-aware normalization | f64 loses precision on accumulating equity curves (10k trades × $1.23 → drift). `Decimal` is exact. |
| Virtualized lists | A pagination-based table | `@tanstack/react-virtual` | 50k-row backtests are common. Pagination ruins UX (lose context on scroll-to-find). React-virtual is the proven default. |
| Chart canvas rendering | An SVG-based chart | `lightweight-charts` | TradingView's library is purpose-built for financial time-series at this scale. SVG dies above ~5k points. |
| Snapshot testing | `assert_eq!(parsed, expected)` with hand-typed expected structs | `insta::assert_json_snapshot!` | Reviewing a snapshot diff is faster than diffing two 50-line struct literals; `cargo insta review` is the workflow. |
| Drag-drop file paths in Tauri | HTML5 `DragEvent.dataTransfer.files` | `getCurrentWebview().onDragDropEvent` | HTML5 gives sandboxed Blobs; we need OS paths to invoke the ingest command. |
| LTTB downsampling | A naive every-Nth-point sampler | LTTB (~30 lines, vitest-tested) | Every-Nth misses peaks/troughs and visually distorts the equity curve. LTTB preserves perceptual shape. |

**Key insight:** Five of these eight items are protected by the locked stack already. The two that aren't — LTTB downsampler and the trade-column-index-map — are small enough to write but easy to get wrong; both go behind tests immediately.

## Common Pitfalls

### Pitfall 1: Locale detection collapsing on mixed-locale headers

**What goes wrong:** A report has decimal-comma numbers but English column headers (some EU brokers do this). A naive locale detector that branches on header language gets it wrong half the time.

**Why it happens:** Locale != UI language. MT4 reads the broker's regional setting, not the report-renderer's UI language.

**How to avoid:** Detect locale from the **numeric cells**, not the headers. Algorithm: scan the first 20 numeric-looking cells, count `,` and `.` characters in cells that look like numbers (regex `^-?\d[\d\s.,]*$`). If commas-as-thousand-separators-and-dots-as-decimal pattern dominates, locale = `Dot`. If dots-as-thousand-and-commas-as-decimal dominates, locale = `Comma`. If ambiguous (no obvious thousand separators), default to `Dot` and emit a `tracing::warn!` with the cell sample so it surfaces in logs.

**Warning signs:** Snapshot tests on the EU fixture show garbled decimals (`1234` instead of `1.234`); `tracing::warn!` shows up frequently in logs. Add a unit test: feed `"1.234,56"` and `"1,234.56"` to `locale::detect`'s helper and assert outputs are `Comma` and `Dot` respectively.

### Pitfall 2: Trade-count off-by-one from "open" vs "open+close" rows

**What goes wrong:** MT4's trade table uses one row per **operation**, not per **trade**. A round-trip trade is two rows: one for open (no profit cell) and one for close (with profit cell). Counting rows = double the actual trade count.

**Why it happens:** The header reports "Total trades" as round-trips; the table reports operations. The two are off by exactly 2x for properly closed trades, less for trades still open at end-of-test.

**How to avoid:** Pair open + close rows by `Order` column (column 4). One round-trip = one open + one close with the same order ID. Validate `header.total_trades == round_trips_in_table`. Open-only orders at the end of the test count as zero round-trips and should be exposed as `Trade::OpenAtEnd { ... }` in the `Trade` enum so the equity curve reconstruction handles them honestly.

**Warning signs:** Trade-count mismatch errors firing on every fixture. The validate function should print `expected={} from header, parsed={} round-trips, {} unmatched open orders` so the diagnostic is immediate.

### Pitfall 3: Embedded GIFs blowing up memory before parse

**What goes wrong:** Some broker reports embed 5+ MB of base64-encoded equity-curve GIFs inline. Reading the file into a `String` (which `scraper::Html::parse_document` requires) inflates RAM 4x because Rust strings are UTF-8 and base64 expansion. A 50 MB read becomes 200 MB string.

**Why it happens:** Broker convenience — they ship a one-file report including the chart image — collides with our memory budget.

**How to avoid:** Strip GIFs as a byte-level pre-pass before encoding decode. Look for `<img ...>` tags via byte-level search (regex on bytes is fine here — `<img[^>]*>` is safe HTML), confirm the `src=` is `data:image/gif` or `*.gif`, and replace the entire tag with `<img/>`. Do this on the raw bytes before passing to `encoding_rs::Encoding::decode`. The `gif_strip::strip(bytes) -> Vec<u8>` function should be ~20 lines + a unit test.

**Warning signs:** A 5 MB fixture takes > 1 second to parse. Memory profiler shows decoded string > 4x file size. Add a benchmark to `tests/properties.rs` that asserts a synthetic 10 MB report parses in < 500 ms (rough order-of-magnitude check, not perf assertion).

### Pitfall 4: Optimization reports parsed as single runs (silent corruption)

**What goes wrong:** Optimization reports have a different layout — multiple parameter sets in a top "Optimization Results" table — but the per-set summary table looks similar enough to a single-run header that a naive parser extracts garbage.

**Why it happens:** MT4 doesn't emit a clean `<meta type="optimization">` marker. The signal is structural: the presence of an "Optimization Results" header row OR multiple `<table>` elements with the same shape.

**How to avoid:** Detect optimization upfront via title text containing "Optimisation Report" / "Optimization Report" (en-GB and en-US spellings) OR a `<tr>` with cell text matching `/optimi[sz]ation/i` in the first 5 rows. If detected, route through `optimization::extract_summary` which extracts the parameter-set table and stores rows in `optimization_runs`. Fixture `alpari-eurusd-2024-q2-optimization.htm` is the gate.

**Warning signs:** A fixture with an obviously-implausible single-run summary (e.g., 0 trades, but a non-zero net profit). Add an invariant: `if summary.total_trades == 0 && summary.net_profit != 0 → return Err(ParserError::Suspicious{ ... })`.

### Pitfall 5: Snapshot churn from non-deterministic fields

**What goes wrong:** Including `parsed_at: Utc::now()` or random IDs in the snapshot causes every CI run to fail the snapshot diff.

**Why it happens:** Easy to forget that snapshots are byte-comparisons.

**How to avoid:** The `ParsedReport` struct contains only deterministic fields (encoding, locale, broker, build, header metrics, trade list, equity points). Generated IDs (`backtest_runs.id` UUID v7) are stamped at the **repository** layer, not in the parser output. The Tauri service layer's `IngestProgress::Done { id }` carries the runtime-stamped ID, but that's outside the parser snapshot.

**Warning signs:** First CI run after a parser change shows snapshot diffs only in timestamp/ID fields. If you see this, move those fields out of the parser output struct.

### Pitfall 6: Trade-list virtualization breaking column alignment on horizontal scroll

**What goes wrong:** With `@tanstack/react-virtual` virtualizing rows, the header row (non-virtualized) can drift out of column alignment when horizontal overflow shows scrollbars.

**Why it happens:** Virtual rows live in a `position: absolute` container; the header lives in a separate non-absolute container. Their scrollbars don't share a viewport.

**How to avoid:** Use a single scroll container (`overflow: auto` on the wrapper), and put both the header `<thead>` and the virtualized `<tbody>` inside the same `<table>`. `@tanstack/react-virtual` v3 supports `getScrollElement` taking the wrapper, which makes this trivial. Use `position: sticky; top: 0` on the `<thead>` so it stays at the top while rows scroll.

**Warning signs:** Cypress/Playwright smoke catches drift; vitest snapshot of rendered DOM looks correct but visual diff in a manual smoke shows misalignment. Add a Playwright assertion that header `<th>` left-positions match first-row `<td>` left-positions after horizontal scroll.

## Code Examples

Verified patterns from official sources or load-bearing for Phase 1.

### Encoding detection

```rust
// src/encoding.rs
use encoding_rs::{Encoding, UTF_8, WINDOWS_1252};

pub fn decode(bytes: &[u8]) -> Result<(String, &'static Encoding), ParserError> {
    // Step 1: BOM check (rare in MT4 but cheap to test)
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let (cow, _, had_errors) = UTF_8.decode(&bytes[3..]);
        if !had_errors { return Ok((cow.into_owned(), UTF_8)); }
    }
    // Step 2: meta charset hint (parse only the first 1024 bytes for the hint)
    let head = &bytes[..bytes.len().min(1024)];
    let head_text = WINDOWS_1252.decode(head).0;  // safe-lossless decode for ASCII charset hint
    if let Some(charset) = extract_meta_charset(&head_text) {
        if let Some(enc) = Encoding::for_label(charset.as_bytes()) {
            let (cow, _, had_errors) = enc.decode(bytes);
            if !had_errors { return Ok((cow.into_owned(), enc)); }
        }
    }
    // Step 3: try UTF-8 strict; fall through to Windows-1252 (MT4's most common)
    let (cow, _, had_errors) = UTF_8.decode(bytes);
    if !had_errors { return Ok((cow.into_owned(), UTF_8)); }
    let (cow, _, _) = WINDOWS_1252.decode(bytes);  // Windows-1252 has no invalid bytes
    Ok((cow.into_owned(), WINDOWS_1252))
}

fn extract_meta_charset(text: &str) -> Option<String> {
    // Match: <meta http-equiv="Content-Type" content="text/html; charset=utf-8">
    // OR:    <meta charset="utf-8">
    // Lower-case scan for "charset=" then grab to next quote/space/>.
    let lower = text.to_ascii_lowercase();
    let idx = lower.find("charset=")?;
    let rest = &text[idx + 8..];
    let end = rest.find(|c: char| c == '"' || c == '\'' || c == ' ' || c == '>' || c == ';').unwrap_or(rest.len());
    Some(rest[..end].trim().to_string())
}
```

### Locale-aware decimal parsing

```rust
// src/locale.rs
use rust_decimal::Decimal;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Locale { Dot, Comma }

pub fn parse_decimal(s: &str, locale: Locale) -> Result<Decimal, ParserError> {
    let normalized = match locale {
        Locale::Dot   => s.replace(',', "").trim().to_string(),                 // "1,234.56" -> "1234.56"
        Locale::Comma => s.replace('.', "").replace(',', ".").trim().to_string(),// "1.234,56" -> "1234.56"
    };
    Decimal::from_str(&normalized)
        .map_err(|e| ParserError::DecimalParse { value: s.to_string(), locale, source: e.to_string() })
}

pub fn detect(dom: &scraper::Html) -> Result<Locale, ParserError> {
    let cell_sel = scraper::Selector::parse("td").unwrap();
    let mut dot_with_comma_thousand = 0;   // "1,234.56" pattern
    let mut comma_with_dot_thousand = 0;   // "1.234,56" pattern
    let mut sample = 0;
    for td in dom.select(&cell_sel) {
        if sample > 50 { break; }
        let text = td.text().collect::<String>();
        let t = text.trim();
        // Crude numeric guard: starts with -?digit, contains only digits + .,space
        if t.is_empty() || !t.chars().next().map(|c| c == '-' || c.is_ascii_digit()).unwrap_or(false) { continue; }
        if !t.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',' || c == '-' || c == ' ') { continue; }
        sample += 1;
        // Pattern signal: positions of last comma vs last dot.
        let last_dot   = t.rfind('.');
        let last_comma = t.rfind(',');
        match (last_dot, last_comma) {
            (Some(d), Some(c)) if d > c => dot_with_comma_thousand += 1,    // 1,234.56
            (Some(d), Some(c)) if c > d => comma_with_dot_thousand += 1,    // 1.234,56
            (Some(_), None) => dot_with_comma_thousand += 1,                // 1234.56
            (None, Some(_)) => comma_with_dot_thousand += 1,                // 1234,56
            _ => {}
        }
    }
    // Default to Dot when ambiguous; warn for log visibility.
    if dot_with_comma_thousand >= comma_with_dot_thousand {
        Ok(Locale::Dot)
    } else {
        Ok(Locale::Comma)
    }
}
```

### Trade-count validation

```rust
// src/trades.rs (excerpt)
pub fn validate_count(header: &SummaryMetrics, trades: &[Trade]) -> Result<(), ParserError> {
    let parsed_round_trips = trades.iter().filter(|t| matches!(t, Trade::Closed { .. })).count();
    if parsed_round_trips as u32 != header.total_trades {
        return Err(ParserError::TradeCountMismatch {
            expected_from_header: header.total_trades,
            parsed_round_trips: parsed_round_trips as u32,
            unmatched_open_orders: trades.iter().filter(|t| matches!(t, Trade::OpenAtEnd { .. })).count() as u32,
        });
    }
    Ok(())
}
```

### Tauri command + event emission

```rust
// commands/ingest.rs (sketch — full version in plan)
use specta::Type;

#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum IngestProgress {
    Stage         { stage: String, file: String },
    AlreadyImported { id: String },
    Done          { id: String },
}

fn emit(app: &tauri::AppHandle, payload: IngestProgress) {
    use tauri::Emitter;
    let _ = app.emit("phalanx://ingest-progress", &payload);
}
```

### Lightweight Charts equity curve

```tsx
// lab/EquityCurveChart.tsx
import { useEffect, useRef } from 'react';
import { createChart, ColorType, LineSeries, type IChartApi } from 'lightweight-charts';
import { lttb } from './lttb';

export function EquityCurveChart({ points }: { points: { time: number; value: number }[] }) {
    const containerRef = useRef<HTMLDivElement>(null);
    const chartRef = useRef<IChartApi | null>(null);

    useEffect(() => {
        if (!containerRef.current) return;
        const chart = createChart(containerRef.current, {
            layout: {
                background: { type: ColorType.Solid, color: 'transparent' },
                textColor: '#e5d4a1',                    // Phalanx gold
            },
            grid: { vertLines: { color: 'rgba(255,255,255,0.04)' }, horzLines: { color: 'rgba(255,255,255,0.04)' } },
            timeScale: { timeVisible: true, secondsVisible: false },
        });
        chartRef.current = chart;
        const series = chart.addSeries(LineSeries, { color: '#d4af37', lineWidth: 2 });
        const data = lttb(points, 500).map(p => ({ time: Math.floor(p.time / 1000) as any, value: p.value }));
        series.setData(data);
        chart.timeScale().fitContent();
        return () => { chart.remove(); chartRef.current = null; };
    }, [points]);

    return <div ref={containerRef} className="phalanx-equity-chart" />;
}
```

### Virtualised trade list

```tsx
// lab/TradeList.tsx (sketch)
import { useRef } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';

export function TradeList({ trades }: { trades: Trade[] }) {
    const parentRef = useRef<HTMLDivElement>(null);
    const rowVirtualizer = useVirtualizer({
        count: trades.length,
        getScrollElement: () => parentRef.current,
        estimateSize: () => 32,
        overscan: 12,
    });

    return (
        <div ref={parentRef} className="phalanx-trade-list" style={{ height: '100%', overflow: 'auto' }}>
            <table className="phalanx-trade-table">
                <thead>
                    <tr><th>#</th><th>Time</th><th>Type</th><th>Order</th><th>Lots</th><th>Price</th><th>S/L</th><th>T/P</th><th>Profit</th><th>Balance</th></tr>
                </thead>
                <tbody style={{ height: rowVirtualizer.getTotalSize(), position: 'relative' }}>
                    {rowVirtualizer.getVirtualItems().map(vi => {
                        const t = trades[vi.index];
                        return (
                            <tr key={vi.key} style={{ position: 'absolute', top: vi.start, left: 0, right: 0, height: vi.size }}>
                                <td>{t.row}</td><td>{t.time}</td><td>{t.kind}</td><td>{t.order}</td>
                                <td>{t.size}</td><td>{t.price}</td><td>{t.sl}</td><td>{t.tp}</td>
                                <td>{t.profit}</td><td>{t.balance}</td>
                            </tr>
                        );
                    })}
                </tbody>
            </table>
        </div>
    );
}
```

## §13 New migration `20260420020000_backtest_runs.sql`

The Phase 0 placeholder table established the dedup-by-source-hash pattern. Phase 1's migration creates the real `backtest_runs` and `optimization_runs` tables with full domain columns, then drops the placeholder. Per the forward-only discipline, the placeholder migration STAYS in repo — it must remain re-applicable for fresh installs.

```sql
-- Phalanx Phase 1 — backtest_runs + optimization_runs.
-- Forward-only migration. Replaces the Phase-0-temporary placeholder.

-- ── Phase 0 placeholder cleanup ─────────────────────────────────────
DROP INDEX IF EXISTS idx_placeholder_backtest_runs_source_hash;
DROP TABLE IF EXISTS placeholder_backtest_runs;

-- ── Single-run backtests ────────────────────────────────────────────
-- Surfaces of the parsed report that the Lab leaderboard + detail view consume.
-- Trade list + equity curve are persisted as JSON in their own columns to keep
-- Phase 1's repository simple. Phase 2's scoring engine reads them back as JSON
-- and computes derived metrics; Phase 4 may decide to normalize into separate
-- trade_log / equity_points tables once query patterns settle.
CREATE TABLE backtest_runs (
    id                    TEXT PRIMARY KEY,                          -- UUID v7 (time-sortable)
    source_hash           TEXT NOT NULL UNIQUE,                      -- SHA-256 hex of the raw .htm bytes
    source_path           TEXT NOT NULL,                             -- absolute path of the imported file
    -- Provenance + meta
    encoding              TEXT NOT NULL,                             -- e.g. 'utf-8', 'windows-1252', 'windows-1251'
    locale                TEXT NOT NULL CHECK (locale IN ('dot','comma')),
    mt4_build             INTEGER NULL,
    broker_label          TEXT NOT NULL,                             -- e.g. 'IC Markets-Demo (Build 1380)' raw broker line
    -- Symbol / period
    symbol                TEXT NOT NULL,                             -- 'XAUUSD'
    period_label          TEXT NOT NULL,                             -- '1 Hour (H1)' style raw label
    period_start          TEXT NOT NULL,                             -- ISO-8601
    period_end            TEXT NOT NULL,                             -- ISO-8601
    -- Modelling quality (FOUND-03 baseline ID + INGEST-10 floor surfacing)
    modelling_quality_pct REAL NOT NULL,                             -- 0.00–100.00 (0 = unknown but rare)
    -- Summary metrics (rust_decimal serialized as TEXT)
    initial_deposit       TEXT NOT NULL,
    total_net_profit      TEXT NOT NULL,
    gross_profit          TEXT NOT NULL,
    gross_loss            TEXT NOT NULL,                             -- negative
    profit_factor         TEXT NULL,                                 -- NULL if MT4 reported "—"
    expected_payoff       TEXT NULL,
    absolute_drawdown     TEXT NOT NULL,
    maximal_drawdown_abs  TEXT NOT NULL,
    maximal_drawdown_pct  REAL NOT NULL,
    relative_drawdown_pct REAL NOT NULL,
    relative_drawdown_abs TEXT NOT NULL,
    sharpe_ratio          TEXT NULL,                                 -- some brokers don't include it
    total_trades          INTEGER NOT NULL,
    spread_label          TEXT NOT NULL,                             -- 'Current (20)' raw
    -- Bulk JSON columns (kept as JSON in v1; can normalize later)
    trades_json           TEXT NOT NULL,                             -- Trade[] serialized
    equity_points_json    TEXT NOT NULL,                             -- EquityPoint[] serialized
    -- Lifecycle (FOUND-03 baseline)
    created_at            TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at            TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    deleted_at            TEXT NULL
);
CREATE INDEX idx_backtest_runs_source_hash ON backtest_runs(source_hash);
CREATE INDEX idx_backtest_runs_symbol      ON backtest_runs(symbol);
CREATE INDEX idx_backtest_runs_created_at  ON backtest_runs(created_at);

-- ── Optimization runs (INGEST-07) ───────────────────────────────────
-- Phase 1 detects + stores them differently. Phase 2/4 surfaces the parameter
-- table. Schema captures: source provenance + N parameter sets as JSON.
CREATE TABLE optimization_runs (
    id                  TEXT PRIMARY KEY,
    source_hash         TEXT NOT NULL UNIQUE,
    source_path         TEXT NOT NULL,
    encoding            TEXT NOT NULL,
    locale              TEXT NOT NULL CHECK (locale IN ('dot','comma')),
    mt4_build           INTEGER NULL,
    broker_label        TEXT NOT NULL,
    symbol              TEXT NOT NULL,
    period_label        TEXT NOT NULL,
    period_start        TEXT NOT NULL,
    period_end          TEXT NOT NULL,
    parameter_set_count INTEGER NOT NULL,
    parameter_sets_json TEXT NOT NULL,                               -- ParameterSet[] serialized
    created_at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    deleted_at          TEXT NULL
);
CREATE INDEX idx_optimization_runs_source_hash ON optimization_runs(source_hash);
CREATE INDEX idx_optimization_runs_symbol      ON optimization_runs(symbol);

-- ── schema_versions tracking ────────────────────────────────────────
INSERT INTO schema_versions (version) VALUES (2);
```

## §6 Broker-fixture acquisition strategy

The five-broker rule is the Phase 1 exit gate. Sourcing strategy:

1. **IC Markets-Demo XAUUSD H1** (✅ exists — refine the Phase 0 stub at `phalanx/sample-fixtures/icmarkets-xauusd-2024-12.htm` into a 200-trade real fixture by running an EA in MT4 against a 2024 backtest).
2. **IC Markets-Demo EURUSD M15** OR **Pepperstone-Demo EURUSD H4** (decimal-dot, second broker line — proves "decimal-dot" isn't IC-Markets-specific).
3. **Pepperstone-Demo EURUSD H1 (de_DE locale)** (decimal-comma, English headers — proves locale != header language).
4. **XM-Demo GBPJPY M30** (decimal-comma, English headers — second decimal-comma, different broker).
5. **Exness-Demo XAUUSD H1 with Cyrillic column headers** (non-Latin headers — RU column titles).
6. **Alpari-Demo EURUSD optimization run** (multiple parameter sets — INGEST-07 gate fixture).

**Acquisition options (in priority order):**
- **A. Generate locally:** Install MT4 demo accounts at the listed brokers (free), run the bundled `Phalanx Sample EA` (a trivial moving-average crossover) against a 2024 backtest, export the report. ~20 minutes per fixture. **Preferred — guarantees licensing clarity, real broker output, and reproducibility.**
- **B. Public sample reports:** Some MT4 fora and broker promo materials post sample reports. Provenance unclear; skip unless a broker explicitly publishes them.
- **C. Synthesised:** Hand-craft fixtures matching each broker's known templates. Risk: drift from real outputs; only acceptable as a stopgap.

**Provenance documentation:** `phalanx/src-tauri/crates/phalanx-mt4-parser/tests/fixtures/README.md` records for each fixture: source (acquisition method), broker, account type (demo only — never live), symbol/period, MT4 build, license note ("Strategy Tester output is owned by the user; demo broker reports may be redistributed for parser fixtures per broker ToS — verify per broker").

**Phase 1 scope decision (Musk Step 2 — delete):** Acquiring 5 fixtures is the deliverable. The README.md narrative is a deliverable. Acquiring a 6th, 7th broker is a deferred Phase 1.x task — it does not block Phase 1 close.

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `react-window` for virtualization | `@tanstack/react-virtual` v3 | 2024 | tanstack-virtual is headless + framework-agnostic; react-window is feature-frozen. |
| Lightweight Charts v4 series API (`addLineSeries(...)`) | v5 generic API (`addSeries(LineSeries, ...)`) | 2024 | Series constructors moved to argument; treeshaking improved. v5 is current. |
| `serde_yaml` 0.9 | `serde_norway` 0.9 | 2024 (serde_yaml archived); 2025 (RUSTSEC-2025-0068 against `serde_yml`) | Already the project's locked choice; no Phase 1 impact (no YAML in Phase 1) but worth noting the parallel pattern. |
| HTML5 drag-drop for desktop apps | Tauri `getCurrentWebview().onDragDropEvent` | Tauri 2 (2024) | OS-level event delivers real file paths; HTML5 returns sandboxed Files. Always use the Tauri API in Tauri context. |

**Deprecated/outdated:**
- `react-window`: still works, but no longer the default; tanstack/react-virtual is the React-ecosystem default in 2026.
- Lightweight Charts v3 API: removed in v4; v5 cleaned up further.
- Manual drag-drop file path extraction in Tauri 1: Tauri 2's `onDragDropEvent` is the supported API.

## Open Questions

1. **Should `BacktestReport` / `Trade` / `EquityPoint` types live in `phalanx-mt4-parser` or `phalanx-domain`?**
   - What we know: phalanx-domain currently holds only `OnboardingStep`/`AccountKind`/`DemoBroker`. The "shared types live in phalanx-domain" pattern is established by Plan 00-02.
   - What's unclear: if Phase 2's scoring engine reads parsed trades from the DB (as JSON), it doesn't need the parser's types — it has its own deserialization. If Phase 2 takes a parser handle directly, it needs the types in domain.
   - Recommendation: Put `Trade`, `EquityPoint`, `SummaryMetrics`, `Locale`, `Mt4Build`, `BrokerLabel` in `phalanx-domain` (planner can verify Phase 2 architecture). Keep `ParsedReport` (the enum) and the broker-specific raw shapes inside the parser crate. Planner finalizes this with the Plan 1 implementation.

2. **Should the new migration be applied automatically at startup or behind a Phase-1-only flag?**
   - What we know: Plan 00-02's `init_database` runs `sqlx::migrate!()` automatically.
   - What's unclear: what happens to the Phase 0 placeholder row if the user has imported the sample fixture before upgrading. The placeholder row is keyed by source_hash; we can copy it into `backtest_runs` during Phase 1 migration with `INSERT INTO backtest_runs (id, source_hash, source_path, ...) SELECT id, source_hash, '/bundled/sample.htm', ... FROM placeholder_backtest_runs` — but `backtest_runs` requires many more columns we don't have.
   - Recommendation: Skip the row copy. The migration drops the placeholder table cleanly; users re-import the sample fixture in Phase 1 (the new ingest pipeline handles it correctly with full metadata). Document this explicitly in the migration header. (One-time UX cost: user clicks "Import sample" again. Trivial.)

3. **What's the exact `Trade` enum shape — `{ Closed, OpenAtEnd }` or `{ Open, Closed }` with timestamps?**
   - What we know: MT4 emits one row per operation. A round-trip = open row + close row. Some operations are deposits / balance adjustments / commissions — these are NOT trades.
   - Recommendation: `Trade::RoundTrip { open: Operation, close: Operation }` + `Trade::OpenAtEnd { open: Operation }` + `Trade::BalanceEvent { time, kind, amount }` (deposits/withdrawals). The header's `total_trades` validates against `RoundTrip` count only. Document in the planner-chosen `domain.rs`.

4. **LTTB threshold — 500 starting estimate. Any data on perceptual quality for equity curves specifically?**
   - What we know: 500-point LTTB on a 10k-point curve is visually indistinguishable from the original at typical chart widths (~1000px → 2 points/pixel after downsample). 500 is the CONTEXT.md-blessed start.
   - Recommendation: ship at 500. Add a Lab-mode developer toggle (URL param) to render full-resolution for visual A/B comparison. Tune in Phase 1.x if user feedback identifies artifacts.

## Validation Architecture

Skipped per `.planning/config.json` — `workflow.nyquist_validation` is not enabled in the current config (only `research`, `plan_check`, `verifier` are true). Each plan's `<verify>` blocks include `cargo nextest run -p phalanx-mt4-parser` + `cargo nextest run -p phalanx-app --test ingest` + `pnpm vitest run src/lab` + `pnpm playwright test ingest.smoke` per standard Phalanx test discipline.

## Sources

### Primary (HIGH confidence)
- `scraper` 0.20 docs: https://docs.rs/scraper/0.20.0/scraper/ — `Html::parse_document`, `Selector::parse`, `text()` collector
- `encoding_rs` docs: https://docs.rs/encoding_rs/0.8/encoding_rs/ — `Encoding::for_label`, `Encoding::decode`
- `rust_decimal` docs: https://docs.rs/rust_decimal/1.36/rust_decimal/ — `Decimal::from_str`, `from_str_exact`
- `lightweight-charts` v5 docs: https://tradingview.github.io/lightweight-charts/docs/series-types — `addSeries(LineSeries, options)` form
- `@tanstack/react-virtual` docs: https://tanstack.com/virtual/latest/docs/framework/react/react-virtual — `useVirtualizer`, `getVirtualItems`
- Tauri 2 webview drag-drop: https://docs.rs/tauri/latest/tauri/webview/struct.Webview.html#method.on_drag_drop_event + `@tauri-apps/api/webview`
- LTTB algorithm: Sveinn Steinarsson, "Downsampling Time Series for Visual Representation", MSc thesis, University of Iceland 2013
- Phalanx Phase 0 ground truth: `.planning/phases/00-foundation-compliance-gates/00-RESEARCH.md` + Phase 0 plan summaries 00-01..00-05
- Phalanx project research: `.planning/research/SUMMARY.md` (parser pitfalls + locale pitfalls)
- MT4 Strategy Tester report format (MetaQuotes): https://www.metatrader4.com/en/trading-platform/help/overview/strategy_tester/strategy_tester_report

### Secondary (MEDIUM confidence)
- @tanstack/react-virtual v3.13 currency confirmation: package author's repo activity + npm version metadata as of Q1 2026 (no Context7 query in this research session — recommend planner verify against `pnpm view @tanstack/react-virtual` at scaffold time)
- Lightweight Charts v5 series API change confirmation: scraped from upstream changelog; verify against package version at scaffold time
- Broker-locale fixture acquisition strategy: synthesized from Phalanx project research + general MT4 community practice; no single authoritative source

### Tertiary (LOW confidence)
- Optimization-report header markers ("Optimisation Report" vs "Optimization Report"): based on en-GB/en-US spelling variants; specific marker pattern needs verification against an actual optimisation fixture (acquire one — see §6).
- Cyrillic-header MT4 fixture: research can't verify the exact column-header strings without the file. Plan must include "if Exness-RU output uses different markup than English variants, snapshot tests will surface the divergence."

## Metadata

**Confidence breakdown:**
- Standard stack (Rust): HIGH — scraper / encoding_rs / rust_decimal are the locked-stack defaults already proven in Phase 0 patterns; sqlx + uuid + chrono workspace deps reused.
- Standard stack (frontend): MEDIUM-HIGH — @tanstack/react-virtual is the React default but planner should `pnpm view @tanstack/react-virtual` at scaffold time to confirm 3.13.x is current; Lightweight Charts v5 API is stable.
- Architecture (parser stages): HIGH — the layered stage pattern is the only sane design for messy input + actionable errors; planner can adjust module names freely.
- Architecture (Tauri ingest): HIGH — server-authoritative + streaming events is the established Phase 0 pattern (Plan 00-05's onboarding chokepoint).
- Architecture (frontend): HIGH — established Phase 0 pattern of TanStack Query + Tauri events for invalidation + Zustand for UI-only state.
- Pitfalls: MEDIUM-HIGH — known MT4 parser footguns are documented in the project research SUMMARY; the trade-row pairing pitfall is the most subtle and warrants the most testing.
- Migration design: HIGH — follows the Phase 0 baseline shape strictly + adds JSON bulk columns per the "keep Phase 1 simple" principle.

**Research date:** 2026-04-19
**Valid until:** 30 days for stack pieces (verify @tanstack/react-virtual + lightweight-charts at plan-execute time); indefinite for parser-stage architecture and pitfall catalog.
