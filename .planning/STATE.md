---
gsd_state_version: 1.0
milestone: v1.0
milestone_name: milestone
status: unknown
last_updated: "2026-04-19T20:30:00.000Z"
progress:
  total_phases: 2
  completed_phases: 1
  total_plans: 9
  completed_plans: 8
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-04-19)

**Core value:** The smoothest equity curve over 10+ years of real backtest data wins — enforced through real MT4 ingestion, mandatory out-of-sample validation, and a composite scoring formula that penalises chop, drawdown, and overfitting.
**Current focus:** Phase 0 — Foundation + Compliance Gates

## Current Position

Phase: 1 of 6 (MT4 .htm Ingestion Vertical Slice)
Plan: 3 of 4 complete (01-01 + 01-02 + 01-03 landed; 01-04 pending)
Status: Phase 1 wave 3 complete — Tauri ingest service + 4 commands + `phalanx://ingest-progress` events + tauri-specta bindings shipped. `services::ingest::run` orchestrates read-bytes -> sha256 -> dedup-by-source-hash (probes both backtest_runs + optimization_runs) -> parse_report -> persist into the right table -> emit Done. AlreadyImported short-circuit on dedup hit. 4 typed Tauri commands wired through tauri-specta: `ingest_report` + `list_recent_runs` + `get_run` + `get_modelling_quality_floor`. Plus a no-op type-marker command so IngestProgress surfaces in bindings.ts for the frontend's typed event listener. AppError gains Parser + Repository(String) + AlreadyImported variants; Config gains `tournament: TournamentConfig { modelling_quality_floor_pct: f64 }` (default 90.0). 6 new integration tests + 2 new config tests. Bindings.ts regenerated with 4 commands + IngestProgress + IngestOutcome + StoredKind + BacktestRunSummary + BacktestRunDetail + transitively-pulled domain types. Plan 01-04 (frontend Lab view) is the final Phase 1 wave.
Last activity: 2026-04-19 — Plan 01-03 landed (2 atomic commits: 5eb9b7e Task 1 — services::ingest orchestration + AppError::Parser/Repository/AlreadyImported variants + From<RepositoryError> impl + Config.tournament.modelling_quality_floor_pct + 6 integration tests + 2 config tests; 2f188c4 Task 2 — commands::ingest with 4 commands + 1 type-marker + BacktestRunSummary/BacktestRunDetail payload types + lib.rs collect_commands! growth from 11 to 16 + bindings.ts regen. 166/166 workspace tests + 2 skipped, +8 net from Plan 01-02 baseline 158. cargo clippy clean. pnpm tsc clean. Vitest 6/6 pass.)

Progress: [█████████░] 89%

## Performance Metrics

**Velocity:**
- Total plans completed: 0
- Average duration: — min
- Total execution time: 0.0 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| - | - | - | - |

**Recent Trend:**
- Last 5 plans: —
- Trend: — (no data yet)

*Updated after each plan completion*

## Accumulated Context

### Decisions

Decisions are logged in PROJECT.md Key Decisions table.
Recent decisions affecting current work:

- Roadmap: 7-phase vertical-slice structure (Phase 0 → Phase 6), derived from research SUMMARY.md and ARCHITECTURE.md vertical-slice ordering.
- Roadmap: methodology JSON Schema freezes at Phase 2 exit (architectural keystone consumed by generator + scorer + trader pool).
- Roadmap: MT4 parser must pass ≥5 broker fixtures (incl. EU decimal-comma + ≥1 non-Latin header) before Phase 1 closes — non-negotiable.
- Roadmap: look-ahead lint built **before** first generator template in Phase 3.
- Roadmap: walk-forward / OOS-degradation penalty + structural risk filter ship in v1 (Phase 2) — non-negotiable, retrofitting forces re-scoring history.
- Roadmap: demo-only enforcement is compile-time absent in v1 (no live code path exists), enforced in Phase 0 + audited in Phase 5.
- 00-02: sqlx 0.8.6 single-version pin (no double-link with tauri-plugin-sql 2.4.0); cargo tree confirms exactly one `sqlx v` line.
- 00-02: storage path resolves to `%LOCALAPPDATA%/dev.phalanx.app/` (Tauri's identifier-based path, not literal `/Phalanx/`); the OneDrive refusal gate is the safety contract, not the suffix.
- 00-02: AppState shape locked — `{ db: SqlitePool, config: Config, _log_guard: WorkerGuard }`. Plans 03/04/05 all inject through this struct.
- 00-02: Single tracing subscriber (no tauri-plugin-log in v1) per Pitfall D; debug_assert! catches double-init regressions.
- 00-02: `app_settings` is a singleton row created in migration 0001 — every later mutation is UPDATE on `id = 1` (Pitfall E).
- 00-02: Runtime-checked sqlx::query throughout; `.sqlx/` offline cache directory reserved (`.gitkeep`) but stays empty until Phase 1 introduces compile-time-checked query macros.
- 00-03: Methodology JSON Schema FROZEN at `schema_version: 1` (METHOD-00 satisfied; Phase 0 architectural keystone). `_schema.v1.json` $id is `https://phalanx.dev/methodology/v1` — absolute URL required by jsonschema 0.18's Draft202012 compiler.
- 00-03: jsonschema 0.18.3 dep enables `draft202012` feature (it's opt-in in 0.18; without it `Draft::Draft202012` doesn't exist).
- 00-03: 1:1 methodology-to-template binding enforced by schema regex (`^[a-z0-9][a-z0-9-]*\.v[0-9]+\.tera$`) AND by `MethodologyValidator::assert_template_exists` at runtime. Phase 2's Tera loader and Phase 3's generator both consume this contract.
- 00-03: Forward-migration shape locked — `migrate_to_current` has v=1 passthrough arm + `UnknownSchemaVersion` catch-all; `rewrite_file` does atomic tempfile + sync_all + rename. Phase 2's first schema bump only adds a match arm.
- 00-03: Defense-in-depth validation — `include_str!` build-time check + `BaseDirectory::Resource` runtime check at startup. Catches drift between the schema-author and sample-author at build, and bundled-vs-installed drift post-build.
- 00-03: All `Methodology` model structs use `#[serde(deny_unknown_fields)]` on top of the schema's `additionalProperties: false`. If the schema ever drifts open at the top level the typed model still rejects.
- 00-04: COMPL-03 enforced as a 4-layer defense — workspace + host Cargo.toml marker comments declaring `live_unsafe` intentionally absent + `AccountKind { Demo }` enum (no Live variant) + trybuild compile-fail proof at `src-tauri/src/tests/compile_fail/no_live_kind.rs` + PowerShell audit script `scripts/audit-no-live-paths.ps1` greps the source tree on every CI run. Removing any one layer still leaves three.
- 00-04: AccountKind contract for Plan 05 + Phase 5 — `match account.kind { AccountKind::Demo => ... }` is the canonical pattern; exhaustive on Demo because no other variant exists. No runtime `is_live()` check needed; absence is the contract.
- 00-04: DISCLAIMER_VERSION = 1, hand-bumped i32 (NOT a build-time hash). DISCLAIMER_TEXT loaded via `include_str!` from `phalanx/resources/disclaimer/v1.md`. `requires_re_acknowledgement(stored: Option<i32>) -> bool` is the gate Plan 05 calls; Plan 02's `app_settings.disclaimer_version` column is the persistence side.
- 00-04: Tests live at `src-tauri/src/tests/` (host crate package boundary), NOT `src-tauri/tests/` as the plan listed. Cargo discovers integration tests at `<package>/tests/` and the host crate package is `src-tauri/src/`.
- 00-04: trybuild `.stderr` snapshot committed at `tests/compile_fail/no_live_kind.stderr`. Without it trybuild fails on first run with "successfully created new stderr files"; with it CI matches the exact rustc E0599 error verbatim.
- 00-04: EULA review template path is `.planning/compliance/metaeditor-eula-review.md` at the REPO ROOT (the project's `.planning/` lives at the repo root, not inside `phalanx/` as the plan listed).
- 00-04: Pre-existing `result_large_err` (6) + `derivable_impls` (2) clippy warnings in `phalanx-app` are now CI-blocking under `cargo clippy --all-targets -- -D warnings`. Predate Plan 04 — visible at commit 0c51b5f under clippy 1.95. Out of scope for COMPL-03; should be cleaned up before Plan 05 lands.
- 00-05: Server-authoritative chokepoint design — `enter_main_app` Rust command is the only door to MainAppShell. Frontend CompleteGate awaits it on mount; on rejection, refetches + falls back to disclaimer. Vitest router.test.tsx (3 tests) is the gate proof. ONBOARD-01..05 satisfied; ONBOARD-04 phase-split honoured (Phase 0 stub + Phase 4 Tournament-mode enforcement gate).
- 00-05: AppError specta::Type via String deferral (`<String as specta::Type>::definition`) — opaque error types cross IPC as `string` in TS without manual primitive declaration; pattern reusable for any future error enum that crosses Tauri.
- 00-05: DEMO_DICT pub const at commands::onboarding (`['demo','Demo','DEMO','TEST','Practice','Sandbox','-DEMO-']`) — Phase 5 extends with ACCOUNT_TRADE_MODE via file bridge + broker-name dictionary. UI honestly displays the three-source plan today; only #1 (Server= substring) fires in Phase 0.
- 00-05: Forward-only migration discipline preserved — new `migrations/20260420010000_placeholder_runs.sql` carries `Phase-0-temporary` header. Phase 1 INGEST migrates rows + drops table in its own forward migration. Migration file STAYS in repo even after drop (sqlx requires re-applicability).
- 00-05: FS-scope extension API confirmed — `app.fs_scope().allow_directory(P, recursive: bool) -> tauri::Result<()>` per tauri-plugin-fs 2.5.0 source. RESEARCH §4.4 caveat resolved.
- 00-05: Window-state Pitfall F mitigated — lib.rs setup hook reads get_onboarding_step + forces 1600x1000 if not Complete (via tauri::async_runtime::block_on against cloned pool); window-state plugin's normal restoration resumes once Complete.
- 00-05: Onboarding tests live at `src-tauri/src/tests/onboarding.rs` (mirrors Plan 04's trybuild placement — host crate's manifest is at `src-tauri/src/Cargo.toml`).
- 01-01: rust_decimal `serde-str` workspace feature flips Decimal default serde to string — Option<Decimal> uses standard serde Option (null-aware). Avoids the broken `serde-with-str`-based per-field `with = rust_decimal::serde::str_option` path whose visitor lacks `visit_unit` for JSON null.
- 01-01: specta workspace dep features += `chrono`, `rust_decimal` so phalanx_domain::backtest types' NaiveDateTime + Decimal fields cross IPC. Plan 01-03 needs no retroactive specta::Type decoration — it was baked in during Task 1.
- 01-01: thiserror `source` field name conflicts with the source-error chain trait — `ParserError::DecimalParse` field renamed to `message: String`. Pattern lock for any future thiserror enum that wants to carry an inner String message.
- 01-01: `clippy::large_enum_variant` allowed on `ParsedReport` — Single is the 99% case (~408 bytes) vs Optimization (~96 bytes); boxing forces hot-path indirection. Documented allow with rationale.
- 01-01: insta `redactions` feature enabled (was opt-in in 1.40); needed for snapshot redactor selectors that elide the trades/equity vectors. Per-test invariant asserts cover what the redaction hides.
- 01-01: parser stage modules are `pub mod` not `pub(crate) mod` — needed so integration tests can import `locale::format_under_locale` etc. directly. Public API consumers should still only call `parse_report`.
- 01-01: broker fixtures synthesised with reproducible RNG seeds + generator script committed alongside (`tests/fixtures/_generate_fixtures.py`). Phase 1.x swap path documented in `tests/fixtures/README.md`. Real-broker swap is one .htm replace + cargo insta test --accept + manual diff review + README provenance update.
- 01-01: Exness Cyrillic fixture HEADER table stays English; only the broker line + trade column headers are Cyrillic. header.rs hasn't grown an i18n label dictionary yet — future-Phase extension when a real Exness export with Cyrillic header labels is in hand. Trade column classifier already has the RU dictionary baked in.
- 01-02: Forward migration `20260420020000_backtest_runs.sql` per RESEARCH §13 — drops `placeholder_backtest_runs` (table + index) + creates `backtest_runs` (28 cols, Decimal-as-TEXT + JSON blobs for trades + equity + locale CHECK) + `optimization_runs` (15 cols, parameter_sets_json) per FOUND-03 baseline. Forward-only discipline preserved: placeholder migration STAYS in repo.
- 01-02: `RepositoryError::Json(#[from] serde_json::Error)` variant added — categorically separate from Sqlx so the host's error mapper can route JSON failures to a distinct AppError flavour. Three host call sites (commands/onboarding.rs, lib.rs, services/sample_fixture.rs) gained matching arms.
- 01-02: Repository write API takes a borrowed input struct (`SingleRunInput<'a>` / `OptimizationRunInput<'a>`) rather than positional args — Plan 01-03's service layer destructures `ParsedReport` variants and constructs the input inline at the call site without cloning vectors.
- 01-02: `OptimizationRunInput::parameter_sets_json: &'a str` is pre-serialised JSON — keeps `phalanx-repository` decoupled from `phalanx-mt4-parser` (no circular dep). Plan 01-03's service does `serde_json::to_string(&parsed.summary.parameter_sets)?` at the call site.
- 01-02: Phase-0 placeholder Rust module neutralised in-place, NOT deleted. `insert_placeholder` + `count_active` are now `#[deprecated]` no-ops (mint UUID v7 + return; return 0). Existing call sites gain `#[allow(deprecated)]`. Full deletion deferred to Phase 1.x cleanup once Plan 01-03's `services::ingest::run` replaces `services::sample_fixture`.
- 01-02: Repository helpers (`locale_to_sql`, `mt4_build_to_sql`, `parse_naive_datetime`, `parse_created_at`) duplicated across `backtest_runs.rs` + `optimization_runs.rs` rather than extracted. Each module stays self-contained; helpers are short enough that drift would be obvious in code review. Extract if a third user emerges.
- 01-02: Repository tests use `SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:")` + `migrate::run` directly (NOT `init_database`) — single-conn pool keeps in-memory state shared across the test; no temp files; sub-second runtime per case.
- 01-02: All sqlx queries continue runtime-checked (`sqlx::query(...).bind(...)`) — `.sqlx/` cache stays empty per Plan 00-02 discipline. Compile-time `query!` macros remain a deferred opt-in.
- 01-03: services::ingest factored into `run` (Tauri-facing, takes &AppHandle) + `run_inner` (test-facing, takes `&mut (dyn FnMut(IngestProgress) + Send)` for emit). The `+ Send` bound on the trait object is load-bearing — without it the future tauri's command macro wraps fails the Send requirement at the `.await` on `tokio::fs::read`.
- 01-03: Dedup pre-check probes BOTH `backtest_runs` AND `optimization_runs` for the source_hash before parsing. The UNIQUE constraint on each table is the race-safe contract; the pre-check is the user affordance (skips the parser cost on an already-imported file).
- 01-03: AppError gains `Parser(#[from] ParserError)` + `Repository(String)` + `AlreadyImported { existing_id }` variants. `From<RepositoryError>` routes Sqlx -> Db, Migrate -> Migrate, Io -> Io, InvalidStoragePath/Json -> Repository(String). All variants surface through the existing String-deferred specta::Type impl with no new specta wiring needed.
- 01-03: AppError::AlreadyImported variant reserved for the UNIQUE-constraint race path (Phase 4 batch concurrency); today the service-layer dedup pre-check returns `Ok(IngestOutcome::AlreadyImported)`, not Err. Variant pre-declared so Phase 4 doesn't need to add it later.
- 01-03: OptimizationRunInput symbol/period defaults synthesised at the IPC boundary because the parser's `OptimizationSummary` lacks symbol/period fields (Phase 1 RESEARCH §6 limitation). Service fills `symbol=""`, `period_label="(optimisation)"`, `period_start/end=now_utc().naive_utc()`. Documented Phase 2/4 extension hook in code.
- 01-03: Config gains `tournament: TournamentConfig { modelling_quality_floor_pct: f64 }` (default 90.0; env override `PHALANX__TOURNAMENT__MODELLING_QUALITY_FLOOR_PCT`). Surfaced via `commands::get_modelling_quality_floor()`. Phase 2 will extend `tournament` with more fields.
- 01-03: tauri-specta type-marker pattern for event payloads — register `_<event>_type_marker() -> Result<Option<PayloadType>, AppError>` no-op command so specta emits the event payload type in bindings.ts. Documented as not-for-runtime-use. Cheaper than mounting typed event channels via tauri-specta's `mount_events` for a v2.0.0-rc.24 release; Phase 4+ may upgrade.
- 01-03: Decimal-as-string at the IPC wire format — every Decimal field on BacktestRunSummary + BacktestRunDetail is rendered as `String` via `Decimal::to_string()`. The frontend parses to a number for display formatting; precision math stays server-side. Matches the workspace `rust_decimal/serde-str` feature established in Plan 01-01.
- 01-03: Integration tests at `src/tests/ingest.rs` reuse the parser crate's fixtures directly via `CARGO_MANIFEST_DIR/../crates/phalanx-mt4-parser/tests/fixtures/<name>.htm`. Avoids drift between two fixture trees; the bundled `phalanx/sample-fixtures/icmarkets-xauusd-2024-12.htm` stub (3.5KB) is untouched (Plan 00-05's onboarding placeholder; Phase 1.x cleanup will replace).

### Pending Todos

- COMPL-05 EULA review awaiting Compliance + Legal sign-off at `.planning/compliance/metaeditor-eula-review.md` — must close before Phase 3 GEN-09 ships.
- Disclaimer copy in `phalanx/resources/disclaimer/v1.md` is a placeholder; final wording awaits Compliance review at Phase 0 sign-off.
- Phase 1.x quality-of-life: swap synthesised broker fixtures for real demo-broker exports per `phalanx-mt4-parser/tests/fixtures/README.md` acquisition guide.
- Phase 1.x quality-of-life: add header-table i18n label dictionary so a real Exness export with Cyrillic header labels (e.g. "Начальный депозит") parses without further header.rs work.

### Blockers/Concerns

- COMPL-05 (MetaEditor auto-compile EULA review) template ready; awaits human Compliance + Legal sign-off before Phase 3 GEN-09 can ship.
- Tera vs askama template-engine decision is open — STACK.md prefers askama (compile-time), ARCHITECTURE.md prefers Tera (runtime-editable). Plan 03 picked Tera (workspace dep); decision effectively settled, document.
- Non-US compliance posture (UK FCA, EU MiFID II, APAC ASIC/MAS) not researched — required before any non-US release; surface in Phase 6 sign-off.

## Session Continuity

Last session: 2026-04-19
Stopped at: Plan 01-03 landed (Phase 1 wave 3 closed). 166/166 workspace tests green + 2 skipped (was 158; +8 net new = 6 services::ingest integration tests + 2 TournamentConfig env-override tests). cargo clippy --workspace --all-targets -- -D warnings stays clean. pnpm tsc --noEmit clean. Vitest 6/6 pass (no regression — bindings.test.ts header check still green). Two atomic commits: 5eb9b7e (Task 1: services::ingest::run + run_inner orchestrator + IngestOutcome/StoredKind/IngestProgress payload types + INGEST_PROGRESS_EVENT const + AppError::Parser/Repository/AlreadyImported variants + From<RepositoryError> impl + Config.tournament.modelling_quality_floor_pct (default 90.0) + 6 ingest tests + 2 config tests; 7 files), 2f188c4 (Task 2: commands::ingest with 4 typed commands [ingest_report, list_recent_runs, get_run, get_modelling_quality_floor] + 1 type-marker command + BacktestRunSummary/BacktestRunDetail payload types + lib.rs collect_commands! growth from 11 to 16 + bindings.ts regen via `pnpm bindings`; 5 files). bindings.ts now contains 16 commands + IngestProgress + IngestOutcome + StoredKind + BacktestRunSummary + BacktestRunDetail + transitively-pulled domain types (Locale, Trade, Operation, EquityPoint, EquityPointKind, TradeKind). Plan 01-04 (frontend Lab view: drop zone + leaderboard + virtualised trade list + Lightweight Charts equity curve + LTTB downsampler) is the FINAL Phase 1 wave.
Resume file: None
