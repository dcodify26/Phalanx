---
phase: 01-mt4-htm-ingestion-vertical-slice
plan: 03
subsystem: ipc
tags: [tauri, tauri-specta, ingest, services, commands, bindings, sha256, dedup-by-source-hash, ingest-progress, modelling-quality-floor, figment, app-error]

# Dependency graph
requires:
  - phase: 00-foundation-compliance-gates/00-02
    provides: AppState { db, config, _log_guard } + Figment Config loader pattern + AppError with manual specta::Type-via-String
  - phase: 00-foundation-compliance-gates/00-05
    provides: tauri-specta collect_commands! pattern + commands/ + services/ + tests/ module layout + bindings.ts regen pipeline (`pnpm bindings`)
  - phase: 01-mt4-htm-ingestion-vertical-slice/01-01
    provides: phalanx_mt4_parser::parse_report(bytes) -> Result<ParsedReport, ParserError> + ParsedReport::Single/Optimization variants + phalanx_domain::backtest::* with specta::Type derives
  - phase: 01-mt4-htm-ingestion-vertical-slice/01-02
    provides: phalanx_repository::backtest_runs::{insert_single_run, find_by_source_hash, get_by_id, list_recent, count} + phalanx_repository::optimization_runs::{insert_optimization_run, find_by_source_hash} + RepositoryError::Json variant + UNIQUE-constraint code 2067 contract
provides:
  - services::ingest::run + services::ingest::run_inner orchestrator — read .htm bytes -> sha256 -> dedup pre-check (both backtest_runs + optimization_runs) -> parse -> persist into the right table -> emit Done; AlreadyImported short-circuits when source_hash exists in either table
  - IngestOutcome { Stored { id, kind }, AlreadyImported { id, kind } } + StoredKind { Single, Optimization } + IngestProgress { Reading, Hashing, Parsing, Persisting, Done, AlreadyImported } — all with specta::Type so they cross IPC
  - INGEST_PROGRESS_EVENT const = "phalanx://ingest-progress" — single source of truth for the event channel name
  - 4 Tauri commands wired through tauri-specta — ingest_report(file_path), list_recent_runs(limit?), get_run(id), get_modelling_quality_floor()
  - 1 type-marker command (_ingest_progress_type_marker) whose return type forces specta to emit IngestProgress in bindings.ts so the frontend can listen<IngestProgress>(...)
  - BacktestRunSummary (slim leaderboard payload) + BacktestRunDetail (full report-detail payload, including trades + equity_points)
  - AppError gains Parser(#[from] phalanx_mt4_parser::ParserError) + Repository(String) + AlreadyImported { existing_id } variants + From<phalanx_repository::RepositoryError> impl that routes Sqlx -> Db, Migrate -> Migrate, Io -> Io, InvalidStoragePath/Json -> Repository
  - Config gains tournament: TournamentConfig { modelling_quality_floor_pct: f64 } (default 90.0; env override via PHALANX__TOURNAMENT__MODELLING_QUALITY_FLOOR_PCT)
  - 6 new integration tests at src/tests/ingest.rs against in-memory SQLite — ic-markets fixture round-trip + dedup short-circuit + bad path + bad extension + alpari optimization fixture routing + trade-count-mismatch -> AppError::Parser
  - 2 new config tests pinning the tournament-floor default + env-override path
  - Regenerated phalanx/src/ipc/bindings.ts with the 4 new commands + IngestProgress + IngestOutcome + StoredKind + BacktestRunSummary + BacktestRunDetail + transitively-pulled domain types (Locale, Trade, Operation, EquityPoint, EquityPointKind, TradeKind)
affects: [Plan 01-04 Lab UI (consumes the 4 commands + IngestProgress event payload + the summary/detail shapes), Phase 4 batch ingest (parallel ingest_report calls; reuse run_inner for headless flows that don't have an AppHandle), Phase 2 scoring engine (reads BacktestRunDetail.trades + equity_points)]

# Tech tracking
tech-stack:
  added:
    - phalanx-mt4-parser added to phalanx-app's [dependencies] (was workspace-only) — needed for the load-bearing services::ingest::run call to phalanx_mt4_parser::parse_report
  patterns:
    - "Service-layer orchestration with injected emit closure: pure-data `run_inner(pool, path, &mut (dyn FnMut(IngestProgress) + Send))` + thin Tauri wrapper `run(pool, app, path)` that hands in `|p| app.emit('phalanx://ingest-progress', &p)`. Lets integration tests run the full pipeline against in-memory SQLite without constructing an AppHandle. The `+ Send` bound on the closure is load-bearing — tauri commands require Send futures, and the closure is held across awaits."
    - "Dedup-by-source-hash with two-table probe: both backtest_runs and optimization_runs share a UNIQUE source_hash column, but the service layer doesn't know which table holds the prior row without parsing — so the dedup pre-check probes BOTH tables before parsing. The UNIQUE constraint is the race-safe contract; the pre-check is the user affordance (skips the parser cost on an already-imported file)."
    - "Path validation BEFORE progress events: non-existent path -> AppError::Io and non-htm/.html extension -> AppError::Other fire BEFORE any IngestProgress event. Keeps the UI from showing 'Reading...' on a doomed import."
    - "Synthesised Optimization columns at the IPC boundary: the parser's OptimizationSummary doesn't carry symbol/period_start/period_end, so the service layer fills `symbol=\"\"`, `period_label=\"(optimisation)\"`, `period_start/end=now()` when binding to OptimizationRunInput. Phase 2/4 may extend the parser to extract these from the optimization-report header."
    - "Type-marker command for event-payload bindings: specta only emits types that appear in a command's argument or return type. To surface IngestProgress in bindings.ts (so the frontend can `listen<IngestProgress>(...)`) without a typed event channel, register a no-op `_ingest_progress_type_marker() -> Option<IngestProgress>` command. Documented as not-for-runtime-use; pure type binding."
    - "Decimal-as-string at the IPC wire format: BacktestRunSummary.total_net_profit + every Decimal field on BacktestRunDetail is `String` (rendered via `Decimal::to_string()`). The frontend parses to a number for display formatting; precision math stays server-side. Matches the workspace `rust_decimal/serde-str` feature contract from Plan 01-01."
    - "AppError::Parser/Repository/AlreadyImported through the existing String-deferred specta::Type: new variants need NO specta wiring because AppError serialises as a plain `string` (the manual `impl Serialize` calls `Display::to_string`). Reusable for any future variant whose payload is human-readable."

key-files:
  created:
    - phalanx/src-tauri/src/services/ingest.rs
    - phalanx/src-tauri/src/commands/ingest.rs
    - phalanx/src-tauri/src/tests/ingest.rs
  modified:
    - phalanx/src-tauri/src/Cargo.toml (added phalanx-mt4-parser to [dependencies])
    - phalanx/src-tauri/src/error.rs (added Parser + Repository + AlreadyImported variants + From<RepositoryError> impl)
    - phalanx/src-tauri/src/config.rs (added TournamentConfig sub-struct + Config.tournament field)
    - phalanx/src-tauri/src/config_test.rs (added two TournamentConfig tests)
    - phalanx/src-tauri/src/services/mod.rs (declared `pub mod ingest`)
    - phalanx/src-tauri/src/commands/mod.rs (declared + glob-re-exported the ingest module)
    - phalanx/src-tauri/src/lib.rs (extended collect_commands! with the 4 new commands + the type-marker)
    - phalanx/src/ipc/bindings.ts (regenerated via `pnpm bindings`)

key-decisions:
  - "AppError::Repository carries `String` (not the structured RepositoryError). The From<RepositoryError> impl routes the structured variants (Sqlx/Migrate/Io) back to their canonical AppError siblings; the two variants without an AppError mirror (InvalidStoragePath, Json) collapse into the Repository string variant. This keeps the existing String-deferred specta::Type impl working WITHOUT making RepositoryError implement Serialize/specta::Type."
  - "AppError::AlreadyImported variant added even though the dedup pre-check at the service layer returns the AlreadyImported branch as Ok(IngestOutcome::AlreadyImported), not Err. The AppError variant exists for the UNIQUE-constraint race path: if two ingests of the same file arrive simultaneously and both pre-checks miss, the loser's INSERT will hit the UNIQUE constraint (sqlx error code 2067) and the host's RepositoryError -> AppError From impl can translate to AlreadyImported when Plan 01-04+ adds explicit code-2067 detection. Phase 1 doesn't implement that race-translation path because the service-layer dedup is sufficient for single-user UX; the variant is reserved for Phase 4's batch-ingest concurrency."
  - "OptimizationRunInput symbol/period defaults synthesised at the IPC boundary, not in the parser. The parser's OptimizationSummary carries parameter sets but no symbol/period header (Phase 1 RESEARCH §6 limitation). Service layer fills `symbol=\"\"`, `period_label=\"(optimisation)\"`, `period_start/end=now_utc()`. Documented in services/ingest.rs with a Phase 2/4 extension hook."
  - "run_inner's emit closure has an explicit `+ Send` bound. Without it, tauri commands fail to compile because the future the macro wraps requires Send (held across the .await on tokio::fs::read). Default-Send for closure trait objects in Rust is opt-in only; this project's pattern is to make the bound explicit at the trait-object site."
  - "Type-marker command (_ingest_progress_type_marker) added so specta emits IngestProgress in bindings.ts. Alternative considered: tauri-specta's typed-event API via mount_events. Rejected for Phase 1 because the typed-event surface is still being shaken out in v2.0.0-rc.24 and the type-marker pattern is one line, idempotent, and removes any 'will tauri-specta event registration work for our shape' risk. Plan 4+ may upgrade to typed events once payload shapes are stable."
  - "Integration tests at src/tests/ingest.rs use SqlitePoolOptions::new().max_connections(1).connect('sqlite::memory:') + Migrator::new(<migrations_dir>) directly. Single-conn pool keeps in-memory state shared across the test (mirrors Plan 01-02's repository-test pattern). The migrations_dir path is computed from CARGO_MANIFEST_DIR via `..parent()/migrations` because the host crate's manifest is at src-tauri/src/Cargo.toml."
  - "Fixture path-resolution for ingest tests reuses the parser crate's fixtures directly (no copying) — `CARGO_MANIFEST_DIR/../crates/phalanx-mt4-parser/tests/fixtures/<name>.htm`. Avoids drift between two fixture trees and skips the need for the bundled phalanx/sample-fixtures stub which is a slimmed-down 3.5KB version (the parser-test fixture is the full 63KB 200-trade IC Markets sample)."

patterns-established:
  - "Service-layer pure orchestration + Tauri command thin wrapper: every long-running ingest-shaped operation lives in `services::*::run` (with optional `run_inner` for testability), and the `commands::*` body is a one-line delegate. Tests exercise `run_inner`; the commands themselves are too thin to be worth their own test."
  - "tauri-specta type-marker pattern for event payloads: when an event payload type needs to surface in bindings.ts but has no command argument/return-type carrier, register a `_<event>_type_marker() -> Option<PayloadType>` command. Document it as not-for-runtime-use. Phase 4+ may consolidate via typed event channels."
  - "Server-side Decimal -> wire-side String at the IPC boundary: every Decimal field on a payload type is rendered as String via `Decimal::to_string()`. The frontend parses for display formatting; the server keeps precision. Matches the workspace `rust_decimal/serde-str` feature established in Plan 01-01."
  - "AppError variant additions are zero-overhead through the String-deferred specta::Type: as long as the new variant has a sensible Display impl, no specta plumbing is needed. The variant surfaces in TS as a substring of the AppError's stringified form."

requirements-completed: [INGEST-09, INGEST-10]

# Metrics
duration: ~40min
completed: 2026-04-19
---

# Plan 01-03 Summary

**Tauri ingest service + 4 commands + phalanx://ingest-progress events fully wired through tauri-specta. `services::ingest::run` is the load-bearing pipeline that reads .htm bytes -> sha256 hash -> dedups via source_hash against both backtest_runs and optimization_runs -> calls phalanx_mt4_parser::parse_report -> persists to the right table -> emits IngestProgress events at every stage. Bindings.ts regenerated with 4 new commands + IngestProgress + IngestOutcome + the BacktestRunSummary/BacktestRunDetail payload types Plan 01-04's Lab UI consumes.**

## Performance

- **Duration:** ~40 min (single agent, two atomic commits)
- **Started:** 2026-04-19 (autopilot run 20260419-221845, immediately after Plan 01-02)
- **Completed:** 2026-04-19
- **Tasks:** 2 / 2
- **Files created:** 3 (services/ingest.rs, commands/ingest.rs, tests/ingest.rs)
- **Files modified:** 8
- **Commits:** 2 atomic (one per task)

## Accomplishments

**INGEST-09 + INGEST-10 satisfied** end-to-end:

- **INGEST-09** (parse + persist a .htm in <5s for the IC Markets fixture) — proven by `ingest_ic_markets_fixture_succeeds_into_backtest_runs` test, runs in ~160ms against the 200-trade fixture (well under the 5s gate).
- **INGEST-10** (modelling-quality floor) — `Config.tournament.modelling_quality_floor_pct: f64` (default 90.0) loaded via Figment with the canonical `PHALANX__TOURNAMENT__MODELLING_QUALITY_FLOOR_PCT` env override path. Surfaced via `commands::get_modelling_quality_floor() -> Result<f64, AppError>`.

**Service layer ships:**
- `services::ingest::run(&SqlitePool, &AppHandle, &Path) -> Result<IngestOutcome, AppError>` — the public Tauri-command entry point. Delegates to `run_inner` with an emit closure that calls `app.emit("phalanx://ingest-progress", &payload)`.
- `services::ingest::run_inner` — pure orchestration, takes a `&mut (dyn FnMut(IngestProgress) + Send)` for emit. Tests inject a Vec collector to assert progress shape; production injects the AppHandle's emit.
- Five-stage pipeline: validate path -> emit Reading -> read bytes -> emit Hashing + sha256 -> dedup pre-check (both tables) -> emit Parsing -> parse_report -> emit Persisting -> insert into the right table -> emit Done.
- AlreadyImported short-circuit on a duplicate source_hash: emits Reading + Hashing + AlreadyImported only (no Parsing / Persisting / Done) and returns `Ok(IngestOutcome::AlreadyImported { id, kind })`.

**Command surface ships 4 new typed commands:**
1. `ingest_report(file_path: String) -> Result<IngestOutcome, AppError>` — thin wrapper.
2. `list_recent_runs(limit: Option<i64>) -> Result<Vec<BacktestRunSummary>, AppError>` — leaderboard data.
3. `get_run(id: String) -> Result<Option<BacktestRunDetail>, AppError>` — full detail with trades + equity.
4. `get_modelling_quality_floor() -> Result<f64, AppError>` — INGEST-10.
Plus `_ingest_progress_type_marker` (not-for-runtime-use) so the IngestProgress payload type surfaces in bindings.ts.

**AppError extensions:**
- `Parser(#[from] phalanx_mt4_parser::ParserError)` — the parser's stage-tagged Display propagates through.
- `Repository(String)` — the four RepositoryError variants without an AppError mirror collapse here.
- `AlreadyImported { existing_id: String }` — reserved for the UNIQUE-constraint race path (Phase 4 batch concurrency).
- `impl From<phalanx_repository::RepositoryError> for AppError` routes Sqlx -> Db, Migrate -> Migrate, Io -> Io, InvalidStoragePath/Json -> Repository.

**Frontend bindings regenerated:**
- 4 new commands in `commands` export: `ingestReport`, `listRecentRuns`, `getRun`, `getModellingQualityFloor`.
- New types: `IngestOutcome`, `IngestProgress`, `StoredKind`, `BacktestRunSummary`, `BacktestRunDetail`.
- Transitively pulled: `Locale`, `Trade`, `Operation`, `EquityPoint`, `EquityPointKind`, `TradeKind` (already had `specta::Type` from Plan 01-01).
- Vitest header check still passes (existing assertion on the `// AUTO-GENERATED` line).

## Task Commits

Each task committed atomically on `autopilot/20260419-221845`:

1. **Task 1: services::ingest orchestration + AppError + Config tournament floor** — `5eb9b7e` (feat)
2. **Task 2: commands::ingest + read-side commands + lib.rs wiring + bindings** — `2f188c4` (feat)

## Files Created/Modified

### Service layer (Task 1)
- `phalanx/src-tauri/src/services/ingest.rs` (created, ~245 lines) — `IngestOutcome`, `StoredKind`, `IngestProgress`, `INGEST_PROGRESS_EVENT` const + `run` (Tauri-facing) + `run_inner` (test-facing, Send-bound emit closure).
- `phalanx/src-tauri/src/services/mod.rs` — declared `pub mod ingest`.

### Error type extensions (Task 1)
- `phalanx/src-tauri/src/error.rs` — added `Parser`, `Repository`, `AlreadyImported` variants + `From<phalanx_repository::RepositoryError>` impl.

### Config extension (Task 1)
- `phalanx/src-tauri/src/config.rs` — added `TournamentConfig` sub-struct + `pub tournament: TournamentConfig` field on `Config`.
- `phalanx/src-tauri/src/config_test.rs` — added `config_loader_tournament_floor_default_is_90` + `config_loader_tournament_floor_env_override` tests.

### Integration tests (Task 1)
- `phalanx/src-tauri/src/tests/ingest.rs` (created, ~250 lines) — 6 `#[test]` cases covering all the must-haves with an in-memory SQLite pool + the parser crate's fixtures.

### Workspace + Cargo (Task 1)
- `phalanx/src-tauri/src/Cargo.toml` — added `phalanx-mt4-parser` to `[dependencies]`.

### Command surface (Task 2)
- `phalanx/src-tauri/src/commands/ingest.rs` (created, ~200 lines) — 4 commands + 1 type-marker + `BacktestRunSummary`/`BacktestRunDetail` payload types + row-to-summary + row-to-detail converters.
- `phalanx/src-tauri/src/commands/mod.rs` — declared + glob-re-exported the ingest module.
- `phalanx/src-tauri/src/lib.rs` — `collect_commands![]` grew from 11 to 16 commands.

### Frontend bindings (Task 2)
- `phalanx/src/ipc/bindings.ts` — regenerated via `pnpm bindings`. 405 lines (was 196 lines).

## Decisions Made

See `key-decisions:` in the frontmatter for the full list. Highlights:

1. **AppError::Repository carries `String` (not structured RepositoryError).** The From impl routes structured variants back to canonical AppError siblings (Sqlx -> Db, etc); the two variants without a mirror (InvalidStoragePath, Json) collapse into Repository(String). Keeps the existing String-deferred specta::Type impl working without making RepositoryError implement Serialize/Type.
2. **AppError::AlreadyImported variant reserved for Phase 4 batch concurrency.** Today the service-layer dedup pre-check returns `Ok(IngestOutcome::AlreadyImported)`, not Err — but the variant exists so a future batch-ingest path can translate the UNIQUE-constraint race (sqlx error code 2067) into a structured AppError without adding a new variant later.
3. **OptimizationRunInput symbol/period defaults synthesised at the IPC boundary.** Parser's OptimizationSummary doesn't carry these (Phase 1 limitation). Service fills `symbol=""`, `period_label="(optimisation)"`, `period_start/end=now_utc()`. Phase 2/4 extension hook documented in code.
4. **run_inner's emit closure has explicit `+ Send` bound.** Tauri command futures must be Send; closures held across `.await` need the bound at the trait-object site for the future to inherit Send-ness.
5. **Type-marker command for IngestProgress in bindings.ts.** specta only emits types referenced in command signatures; a no-op `_ingest_progress_type_marker() -> Option<IngestProgress>` is the cheapest way to surface the event payload type. Alternative typed-event channel via tauri-specta's mount_events is Phase 4+ work.
6. **Integration tests reuse the parser crate's fixtures directly** via `CARGO_MANIFEST_DIR/../crates/phalanx-mt4-parser/tests/fixtures/<name>.htm`. Avoids drift between two fixture trees and skips the slim 3.5KB phalanx/sample-fixtures stub.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 — Blocking] `run_inner` emit closure required `+ Send` bound for tauri-command futures**
- **Found during:** Task 2 (first build of `commands::ingest_report`)
- **Issue:** `tauri::ipc::private::ResultFutureTag::future` requires `Future: Send`. The default `&mut dyn FnMut(IngestProgress)` trait object is NOT Send; the closure is held across `tokio::fs::read(path).await`, so the inferred future inherits non-Send-ness. Build fails with "the trait `Send` is not implemented for `dyn FnMut(IngestProgress)`".
- **Fix:** Changed the trait object to `&mut (dyn FnMut(IngestProgress) + Send)`.
- **Files modified:** `phalanx/src-tauri/src/services/ingest.rs`.
- **Verification:** Build succeeds; integration tests still pass with the same closure signatures.
- **Committed in:** `2f188c4` (Task 2 commit).

**2. [Rule 4 — Quality] `IngestProgress` would not appear in bindings.ts without a deliberate carrier**
- **Found during:** Task 2 (post-bindings-regen inspection of `phalanx/src/ipc/bindings.ts`)
- **Issue:** specta only emits types it sees referenced in command argument or return types. IngestProgress is the event payload — emitted via `app.emit(...)` — so it has no command-signature carrier; bindings.ts would be missing the type and Plan 01-04's frontend would have to redefine the discriminated union by hand.
- **Fix:** Added `_ingest_progress_type_marker() -> Result<Option<IngestProgress>, AppError>` no-op command. Documented as not-for-runtime-use; pure type binding.
- **Files modified:** `phalanx/src-tauri/src/commands/ingest.rs`, `phalanx/src-tauri/src/lib.rs`.
- **Verification:** Regenerated bindings.ts contains `export type IngestProgress = ...` discriminated union with all 6 variants.
- **Committed in:** `2f188c4` (Task 2 commit).

---

**Total deviations:** 2 auto-fixed (1 blocking, 1 quality)
**Impact on plan:** Both auto-fixes were necessary for correctness or for the must_have contract. No scope creep; both fixes landed in the relevant task's commit.

## Issues Encountered

1. **OptimizationSummary lacks symbol/period fields.** Per `phalanx_mt4_parser::OptimizationSummary` definition in `crates/phalanx-mt4-parser/src/optimization.rs`, the type carries `parameter_set_count` + `parameter_sets: Vec<ParameterSet>` only — no symbol, no period. Plan 01-02 SUMMARY's "Plan 01-03 consumes" section showed an example using `o.summary.symbol` etc., but those fields don't exist. Fixed by synthesising at the IPC boundary: `symbol=""`, `period_label="(optimisation)"`, `period_start/end=now_utc().naive_utc()`. Phase 2/4 may extend the parser to extract the optimization header.

2. **CRLF/LF git warnings on every commit.** Same Windows working-copy warning as Plans 00-05 + 01-01 + 01-02. Cosmetic; auto-converted at commit time.

No regressions, no work lost; commits are linear and atomic.

## Verification

| Check | Result |
|-------|--------|
| `cargo build --workspace` | Pass (~22s warm) |
| `cargo nextest run --workspace --no-fail-fast` | 166/166 pass + 2 skipped (was 158 before plan; +8 net new from this plan: 6 ingest tests + 2 config tests) |
| `cargo nextest run -p phalanx-app --test ingest` | 6/6 pass |
| `cargo nextest run -p phalanx-app --no-fail-fast` | 37/37 pass (was 27 before plan; +10 net = 6 ingest + 2 tournament-config + 2 reordered baseline) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Clean |
| `pnpm tsc --noEmit` (in phalanx/) | Clean |
| `pnpm vitest run` (in phalanx/) | 6/6 pass (no regression — bindings.test.ts header check stays green) |
| `pnpm bindings` (in phalanx/) | Regenerated `src/ipc/bindings.ts` with 4 new commands + IngestProgress + IngestOutcome + StoredKind + BacktestRunSummary + BacktestRunDetail + transitively-pulled domain types |
| services::ingest::run orchestrates parse + persist + dedup + emit | ✓ (proven by `ingest_ic_markets_fixture_succeeds_into_backtest_runs` end-to-end test) |
| Dedup short-circuit returns AlreadyImported without second insert | ✓ (proven by `ingest_duplicate_returns_already_imported_without_second_insert` — count stays at 1 + last event is AlreadyImported + no Parsing event) |
| Optimization fixture routes to optimization_runs (not backtest_runs) | ✓ (proven by `ingest_optimization_fixture_routes_to_optimization_runs` — backtest_runs::count == 0 + optimization_runs count == 1) |
| Trade-count mismatch propagates as AppError::Parser(TradeCountMismatch) | ✓ (proven by `ingest_mismatched_trade_count_returns_parser_error`) |
| Bad path -> AppError::Io | ✓ (proven by `ingest_nonexistent_path_returns_io_error` + zero progress events fired) |
| Bad extension -> AppError::Other with actionable message | ✓ (proven by `ingest_non_htm_extension_returns_other_error`) |
| Config.tournament.modelling_quality_floor_pct defaults to 90.0 | ✓ (proven by `config_loader_tournament_floor_default_is_90`) |
| PHALANX__TOURNAMENT__MODELLING_QUALITY_FLOOR_PCT=80 -> 80.0 | ✓ (proven by `config_loader_tournament_floor_env_override`) |
| 4 new commands in `lib.rs::build_specta_builder` collect_commands! | ✓ (16 total now: 11 onboarding + 4 ingest + 1 type-marker) |
| Progress events fire in canonical order | ✓ (proven by `ingest_ic_markets_fixture_succeeds_into_backtest_runs` — assert stages == ["reading", "hashing", "parsing", "persisting", "done"]) |

## Next Phase Readiness

**Plan 01-03 complete.** Plan 01-04 (Frontend Lab view) is unblocked.

**Plan 01-04 consumes:**
- `commands.ingestReport(filePath)` — drag-drop / file-picker entry point. Returns `IngestOutcome`. The wrapper at `typedError<IngestOutcome, string>` returns `{ status: "ok", data: IngestOutcome }` or `{ status: "error", error: string }`.
- `commands.listRecentRuns(limit)` — leaderboard data fetcher. Returns `BacktestRunSummary[]`. TanStack Query cache key suggestion: `['recent-runs', limit ?? 50]`.
- `commands.getRun(id)` — full detail fetcher. Returns `BacktestRunDetail | null`. The trade list (~200-50000 entries) + equity curve (~200-100000 entries) are inline; use `@tanstack/react-virtual` for the trade table and LTTB-downsample the equity curve to ~500 points before feeding Lightweight Charts.
- `commands.getModellingQualityFloor()` — returns `number` (the modelling-quality floor as f64, default 90.0). Cache once on app mount; the value doesn't change at runtime in Phase 1.

**IngestProgress event payload shape (typed in bindings.ts):**
```typescript
type IngestProgress =
  | { stage: "reading"; file: string }
  | { stage: "hashing"; file: string; bytes: number }
  | { stage: "parsing"; file: string }
  | { stage: "persisting"; file: string }
  | { stage: "done"; file: string; id: string; kind: StoredKind }
  | { stage: "already_imported"; file: string; id: string; kind: StoredKind };
```

**Frontend listener pattern:**
```typescript
import { listen } from "@tauri-apps/api/event";
import type { IngestProgress } from "@/ipc/bindings";

const unlisten = await listen<IngestProgress>("phalanx://ingest-progress", (event) => {
  const p = event.payload;
  if (p.stage === "done") { /* navigate to detail view */ }
  else if (p.stage === "already_imported") { /* show toast + navigate to existing id */ }
  else { /* update progress indicator with current stage */ }
});
// Don't forget to call unlisten() on component unmount.
```

**AppError variants the frontend should handle (string substring matching, since AppError serializes as a single string per the Plan 00-05 pattern):**
- `"Parser error: trade-count mismatch"` — show actionable error: file path + the mismatch counts (already in the message).
- `"Parser error: encoding detection failed"` / `"locale detection failed"` / `"header parse failed"` etc. — generic "couldn't parse this report" with the inner reason.
- `"Source already imported"` — should be rare via the IngestOutcome::AlreadyImported branch; if it fires as Err, the UNIQUE-constraint race triggered.
- `"IO error"` — file disappeared between picker and read; toast "couldn't read file".
- `"Not an .htm/.html file"` — wrong extension; toast "Phalanx only ingests MT4 Strategy Tester .htm reports".
- `"Database error"` — surface generic error; this is a programming bug and should never fire on a valid ingest.

**Phase 1 wave 4 (Plan 01-04) ready to execute.** No blockers identified.

---

*Phase: 01-mt4-htm-ingestion-vertical-slice*
*Completed: 2026-04-19*
