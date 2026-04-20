---
gsd_state_version: 1.0
milestone: v1.0
milestone_name: milestone
status: unknown
last_updated: "2026-04-20T16:51:49.736Z"
progress:
  total_phases: 4
  completed_phases: 4
  total_plans: 17
  completed_plans: 17
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-04-19)

**Core value:** The smoothest equity curve over 10+ years of real backtest data wins — enforced through real MT4 ingestion, mandatory out-of-sample validation, and a composite scoring formula that penalises chop, drawdown, and overfitting.
**Current focus:** Phase 0 — Foundation + Compliance Gates

## Current Position

Phase: 3 of 6 (MQL4 EA Generator)
Plan: 4 of 4 complete — Phase 3 Wave 3 landed (Plan 03-04: host commands + generate UI + Monaco MQL4 grammar + confirm modal)
Status: Phase 3 ALL PLANS COMPLETE (4/4). Awaiting orchestrator verify_phase_goal step before Phase 3.1 or Phase 4.
Last activity: 2026-04-20 — Plan 03-04 landed (commits: 79721de Task 1 — host services + AppState; 5dcd735 Task 2 — /generate route + Monaco grammar + confirm modal; checkpoint closed on user test-level approval).

Progress: [████████░░] 100% (4/4 Phase 3 plans)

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
| Phase 02 P02 | 150 | 3 tasks | 25 files |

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
- 01-04: Three-state ModellingQualityBadge boundary lock — pct >= floor (gold/Tournament), 25 <= pct < floor (amber/Lab-only), pct < 25 (red/Synthetic). Floor injected as a prop from a useQuery key ['mq-floor'] cached forever (Phase 1 doesn't change at runtime); 25% lower bound hardcoded per CONTEXT decision (synthetic-tick failure mode from PITFALLS.md). Pattern reusable for any Phase 2/4 quality gate with a config-driven threshold.
- 01-04: DropZone consumes paths via Tauri OS-level `getCurrentWebview().onDragDropEvent` (NOT HTML5 DragEvent.dataTransfer.files). HTML5 returns sandboxed Blobs without OS paths; we need real paths to invoke commands.ingestReport(path). File-picker fallback uses @tauri-apps/plugin-dialog `open({ filters: [{ extensions: ['htm','html'] }] })`. Pattern locked for any future Phase 4 batch-ingest drop targets.
- 01-04: Local IngestProgress declaration in `src/lab/types.ts` mirroring the Rust enum, even though Plan 01-03's type-marker command surfaces it transitively in bindings.ts. The local mirror keeps the Lab module self-documenting + decouples from bindings.ts file structure. Cross-reference comment on both sides — change one, change the other in the same commit.
- 01-04: EquityCurveChart same-second dedup BEFORE setData — Lightweight Charts v5 requires strictly increasing time values; equity points may share a UNIX second on rapid trades. Linear pass keeping last balance per second. Correctness-load-bearing.
- 01-04: TradeList rowsFor(trade) flattens Trade variants for the virtualizer's count: RoundTrip → 2 rows (open + close), OpenAtEnd → 1, BalanceEvent → 1. The virtualizer counts FLAT rows, not trade objects. Pattern reusable for any future virtualised list rendering tagged-union variants with different visual row counts.
- 01-04: Lightweight Charts v5 generic API: `chart.addSeries(LineSeries, {...})` NOT v4's `chart.addLineSeries({...})`. The v5 LineSeries import is a bare type, not a constructor. Per RESEARCH §Pattern 4 + §What's Changed Since Cutoff.
- 01-04: useIngestReport mutation auto-selects the just-imported (or dedup-resolved) row's id via `setSelectedId(outcome.id)` in onSuccess. Both IngestOutcome variants (Stored / AlreadyImported) carry an id, so the user lands in the detail view immediately whether the file was new or already imported. Removes a click for the keystone Phase 1 happy path.
- 01-04: Playwright smoke spec at test/e2e/ingest.smoke.spec.ts scaffolded but `.skip`'d. Tauri+Playwright drag-drop is brittle (the OS-level webview drop event isn't reachable via Playwright; the file-picker dialog isn't easily mockable from the e2e harness). Vitest LabView.test.tsx covers the equivalent flow at the JS layer. Phase 4 Tournament UX work owns lifting the skip once tauri-driver harness matures.
- 01-04: Vitest jsdom virtualizer setup pattern locked for any future virtualised-list test — patch Element.prototype.getBoundingClientRect + HTMLElement clientHeight/offsetHeight + globalThis.ResizeObserver in beforeAll so @tanstack/react-virtual's measurement layer reports a non-zero viewport. Without these patches the virtualizer renders zero rows in jsdom. Scope kept to the test file (NOT promoted to test/setup.ts) so the patch's blast radius is bounded.
- 01-04: MainAppShell rewritten to render `<LabView />` in flex column with min-h-0 + StartTournamentButton in a footer bar. ONBOARD-04 chokepoint preserved exactly (clicking the button still fires TickDataWizardModal — Phase 4 will replace the click with the real Tournament action wired through the wizard-completed gate). router.test.tsx 3-test chokepoint LOGIC unchanged; only 2 assertion text updates from "Welcome to Phalanx" → lab-view test id.
- 02-01: MethodologyRegistry uses tokio::sync::RwLock (not std::sync::RwLock) — async Tauri command handlers can't block on a std lock without deadlocking the worker thread. RESEARCH §Pattern 1 + §Pitfall 7.
- 02-01: Per-id save mutex is the contract for concurrent edits — `Arc<tokio::sync::Mutex<()>>` per-id from a `std::sync::Mutex<HashMap<Id, Arc<Mutex>>>` get-or-insert lookup. Outer-blocking + inner-async is correct because no `.await` happens while the outer is held. Saves of the SAME methodology serialise; saves of DIFFERENT methodologies proceed in parallel.
- 02-01: id-mismatch defense in save_methodology — methodology.id (in YAML body) MUST equal route id argument or save fails with MethodologyError::IdMismatch. Prevents the editor from accidentally renaming a methodology by changing the id: field.
- 02-01: JsonValue newtype wrapper around serde_json::Value — custom Serialize round-trips through a JSON-encoded string at the IPC wire (specta 2.0.0-rc.24's serde_json::Value impl emits broken recursive references); custom deserialize_any preserves the YAML structural decoding path. JsonValue::specta::Type defers to <String as specta::Type>::definition. TS side gets `default: string` + `values: string[]`; the editor's Form mode parses via JSON.parse keyed on the sibling `kind:` field.
- 02-01: skip_serializing_if dropped from every Option<*> field on Methodology + nested structs — specta 2.0.0-rc.24's unified mode rejects conditional omission. Optional fields serialise as `null` instead of being omitted; slight wire bloat, no semantic change.
- 02-01: Wave-2 coordination via pre-declared placeholder files. Plans 02-02/03 OVERWRITE the placeholders via full Write (not Edit). No merge conflict because placeholder content is single-line stubs. Pre-declared: services/scoring.rs, services/tournament.rs, commands/scoring.rs, commands/tournament.rs, phalanx-repository::{scores, tournament_seasons, season_transitions, audit_log} + AppError::Scoring + AppError::Tournament variants + SCORING_FORMULA_VERSION = 1 const. lib.rs::collect_commands![] gains a section comment block above Plan 02-01's commands so Wave 2 plans append to the right slot without diffing into prior lines.
- 02-01: methodology_smoke_check stays in place after registry wiring — runs BEFORE AppState construction in the bringup ordering (fail-loud sentinel against bundled-resource regression); the registry's own load pass at startup is the second defense layer (validates the same files via the typed registry path).
- 02-01: 7 new starter methodology YAMLs authored with no fabricated quotes per HOF-04 spirit. Citations point to Investopedia / Wikipedia / Bollinger.com / Inner Circle Trader's official YouTube channel / HarmonicTrader.com / BabyPips. Each declares ≤5 free parameters (TOURN-08 default cap) + risk_hints with expected_trades_per_month + expected_drawdown_pct (Phase 2 scoring engine's overfit canary).
- 02-01: Manual `impl Debug for MethodologyRegistry` (not derive) because MethodologyValidator wraps jsonschema::JSONSchema which doesn't derive Debug. Surfaces dir + finish_non_exhaustive() — sufficient for `expect_err` panic messages.
- 02-01: MethodologyError gains IdMismatch + DuplicateId + NotFound variants. AppError::Methodology already exists; no AppError change needed for these.
- 02-01: specta workspace dep features += `serde_json` (was just `derive`, `chrono`, `rust_decimal`). Required so Methodology can derive specta::Type even with the JsonValue wrapper — adding `#[derive(specta::Type)]` to Parameter forced the feature flag.
- 02-01: Schema_version stays at 1 — no Phase 2 schema bump per the FROZEN contract from Plan 00-03. METHOD-02 honoured.
- [Phase 02]: SCORING_FORMULA_VERSION = 1 locked; structural-risk filter runs before scoring (SCORE-04); OOS drop_ratio clamped [0, 0.5]; ScoringWeights defined in scoring crate not host (pure crate constraint); scores table breakdown_json blob + numeric summary columns; eager scoring via tokio::spawn with 4-permit semaphore
- 02-03: Season state = fold of season_transitions event log (append-only); no mutable state written to tournament_seasons.current_phase — current state derived at read time by replaying transitions. Enables full audit trail + time-travel debugging at zero extra cost.
- 02-03: audit_log.kind column has NO CHECK constraint — open kind string so Phase 5 new AuditEventKind variants require no migration. JSON {tag:...} serde extraction at write time, not at read time.
- 02-03: enforce_tournament_gates collect-all rejections (returns Vec<GateRejection> not first-fail) — shows user ALL failing gates in one pass, avoiding multi-round submission friction.
- 02-03: WFO default 12/3/3 months (IS=12, step=3, OOS=3) for all families in Phase 2 via family_default() helper; Phase 4 introduces per-family defaults once MQL4 generator runs real data.
- 02-03: top-3 selection filter: ≥70% positive OOS windows AND final_score sort descending. The 70% threshold is Phase 2's conservative guard against lucky IS/OOS splits; Phase 4 may tune.
- 02-03: phalanx-tournament pure crate MUST NOT depend on tokio/sqlx/tauri — services/tournament.rs is the only async/IO layer. Verified by Cargo.toml dep list.
- 02-03: SensitivityResult stub { holds: true, perturbations: vec![] } — Phase 4 wires real MT4 perturbation execution. Stub passes all gates so Phase 2 can exercise the full pipeline without MT4 runner.
- 02-03: Runtime sqlx::query() throughout repository modules (tournament_seasons, season_transitions, audit_log) — consistent with existing backtest_runs.rs pattern; .sqlx/ cache stays empty.
- 02-04: Monaco YAML worker uses Vite worker.format:es to bundle yaml.worker correctly in Tauri webview. Inline _schema.v1.json via ?raw import avoids network fetch inside Tauri sandbox.
- 02-04: Singleton phalanx://score-complete listener in LabView (not per-hook) avoids N event subscriptions for N leaderboard rows. TanStack Query deduplicates identical queryKeys for ScoreCell per-row hook pattern.
- 02-04: breakdown_json parsed in ScoreBreakdownPanel — the TEXT blob from Rust contains full per-component metrics/weights needed for the Recharts BarChart; summary columns (final_score, is_score) are also available directly on ScoreBreakdownView.
- 02-04: JSX rejected in .ts test setup file — used React.createElement in vi.mock factories for monaco stub. noUncheckedIndexedAccess required ! assertion on test fixture array accesses.
- 02-04: Fake timer conflicts with waitFor internal polling in Vitest — YamlMode debounce test uses real timers + waitFor({ timeout: 2000 }) instead of vi.useFakeTimers() + vi.advanceTimersByTime.
- 03-01: shift_literal schema extension is v1 ADD-ONLY — schema_version stays at 1 (FROZEN contract from Plan 00-03 preserved). allOf/if/then conditional enforces integer-only + min >= 1 when kind == shift_literal. Existing methodologies unaffected.
- 03-01: phalanx-mql4-lint pure crate is the single home for look-ahead lint. Plan 00-01 stub at phalanx-mql4-gen/src/bin/lint.rs deleted; only phalanx-mql4-lint/src/bin/lint.rs exists workspace-wide.
- 03-01: ParameterKind serde rename changed from lowercase to snake_case — existing variants identical under both conventions; ShiftLiteral needs snake_case.
- 03-01: ordersend_sl test fixtures use entry_price variable (not raw Bid/Ask) to isolate ordersend_sl rule from banned_tokens cross-firing.
- 03-01: GEN-02 enforcement point is CI-only (phalanx-mql4-lint binary runs on every PR); re-linting post-render deleted per Musk Step 2 (templates are checked in, CI catches every change).
- 03-01: Wave 2+3 pre-declared placeholder pattern extended from Phase 2 to Phase 3 — services/generate.rs, commands/generate.rs, magic_numbers.rs, ea_files.rs are single-line stubs; AppError::Generator/Lint/MagicExhausted pre-declared without From<> impls.
- 03-02: Metadata header PREPENDED in Rust outside Tera render (emit_header() called after tera.render()) — template authors cannot drop the synthetic-curve disclaimer; SYNTHETIC_CURVE_DISCLAIMER const is a pub export for Compliance grep-audits.
- 03-02: Tera autoescape_on(vec![]) explicit in build_tera() — MQL4 { } chars must not be HTML-escaped; documented in lib.rs + metadata.rs.
- 03-02: MarketInfo(MODE_ASK/BID) required everywhere instead of raw Bid/Ask — phalanx-mql4-lint banned_tokens rule is not comment-aware, fires on Bid/Ask even in Tera {# #} comments and MQL4 comments.
- 03-02: FIXTURES const slice over insta::glob feature — simpler, no feature flag needed, Phase 3.1 appends entries without harness rewrite.
- 03-02: donchian YAML symbols updated to [XAUUSD, GBPJPY] (from [XAUUSD, EURUSD]) per TOURN-04 default symbols; 5 parameters added (channel_period, atr_period, atr_mult, risk_pct, entry_shift:shift_literal).
- 03-03: SQLite error code for PK violation = 1555 (SQLITE_CONSTRAINT_PRIMARYKEY) in this environment — RESEARCH §Section 5 MEDIUM confidence resolved. Allocator accepts both 1555 + 2067 belt-and-suspenders.
- 03-03: Partial UNIQUE index (WHERE deleted_at IS NULL) is the ONLY correct way to enforce active-row uniqueness in SQLite — table-level UNIQUE(col, nullable_col) treats NULL != NULL so two active rows can share the same path without violating it.
- 03-03: schema_versions version numbering is workspace-global (sequential across all plans); version 4 was claimed by Plan 02-03 (tournament), generator migration uses version 5.
- 03-03: regex promoted to workspace dep — phalanx-mql4-lint, phalanx-app (magic pre-scan) both use regex.workspace = true; avoids duplicate instantiation.
- 03-03: Never-reclaim + MAX(magic)+1 strategy: revoked rows stay in table; MAX()+1 always advances past them; gap-finding is unnecessary when never-reclaim is invariant.
- 03-04: GEN-09 SUPERSEDED — Phalanx never invokes metaeditor.exe; user compiles via their own Python pipeline. Module doc comment at services/generate.rs cross-references .planning/compliance/metaeditor-eula-review.md (status: N/A — SUPERSEDED). EULA exposure sidestepped entirely.
- 03-04: Monaco MQL4 Monarch grammar ported as ~200-line custom grammar (mql4-monarch.ts) — keyword/type/constant/preprocessor token classes for readable MQL4 syntax highlighting in preview pane. Reusable by any future MQL4 editor surface.
- 03-04: ESC → Cancel revokes magic number: ConfirmGenerateModal's focus-trap ESC handler calls generate_cancel before unmount — prevents orphaned magic allocations. Magic allocation lifecycle locked: allocate (generate_preview) → present in modal → revoke on cancel/ESC/failure → consume on confirm.
- 03-04: Path-traversal guard shape: fs::canonicalize(dest_path).starts_with(experts_dir) — explicit canonicalise-then-prefix-assert defeats symlink attacks on the MT4/Experts/ write path.
- 03-04: React.lazy for Monaco bundle deferral: /generate route lazy-loads GenerateView so ~1MB Monaco chunk only fetches on first navigation to Generate tab — preserves Lab startup performance.
- 03-04: Tauri command triad for atomic async operations generalised: *_preview (reserve + render + validate), *_confirm (write + consume reservation), *_cancel (release reservation). Reusable for any two-phase commit in Phase 4+.
- 03-04: Checkpoint closed on test-level evidence (option B): 6/6 Rust generate tests + 9/9 magic allocator tests + 10/10 Vitest generate tests accepted as sufficient by user. Full pnpm tauri dev manual walkthrough deferred; Phase 3 completion status unaffected.

### Pending Todos

- COMPL-05 EULA review: N/A — SUPERSEDED. GEN-09 rescoped so Phalanx never invokes metaeditor.exe; see .planning/compliance/metaeditor-eula-review.md.
- Disclaimer copy in `phalanx/resources/disclaimer/v1.md` is a placeholder; final wording awaits Compliance review at Phase 0 sign-off.
- Phase 1.x quality-of-life: swap synthesised broker fixtures for real demo-broker exports per `phalanx-mt4-parser/tests/fixtures/README.md` acquisition guide.
- Phase 1.x quality-of-life: add header-table i18n label dictionary so a real Exness export with Cyrillic header labels (e.g. "Начальный депозит") parses without further header.rs work.

### Blockers/Concerns

- COMPL-05 (MetaEditor auto-compile EULA review) template ready; awaits human Compliance + Legal sign-off before Phase 3 GEN-09 can ship.
- Tera vs askama template-engine decision is open — STACK.md prefers askama (compile-time), ARCHITECTURE.md prefers Tera (runtime-editable). Plan 03 picked Tera (workspace dep); decision effectively settled, document.
- Non-US compliance posture (UK FCA, EU MiFID II, APAC ASIC/MAS) not researched — required before any non-US release; surface in Phase 6 sign-off.

## Session Continuity

Last session: 2026-04-20
Stopped at: Plan 03-04 complete (Wave 3 of Phase 3). Phase 3 now 4/4 complete. All waves done. Awaiting orchestrator verify_phase_goal for Phase 3 before Phase 3.1 or Phase 4. Key commits: 03-04 [79721de Task 1 — host services, 5dcd735 Task 2 — /generate UI].
Resume file: None
