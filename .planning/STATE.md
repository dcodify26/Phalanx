---
gsd_state_version: 1.0
milestone: v1.0
milestone_name: milestone
status: unknown
last_updated: "2026-04-20T00:27:35.209Z"
progress:
  total_phases: 1
  completed_phases: 1
  total_plans: 5
  completed_plans: 5
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-04-19)

**Core value:** The smoothest equity curve over 10+ years of real backtest data wins — enforced through real MT4 ingestion, mandatory out-of-sample validation, and a composite scoring formula that penalises chop, drawdown, and overfitting.
**Current focus:** Phase 0 — Foundation + Compliance Gates

## Current Position

Phase: 0 of 6 (Foundation + Compliance Gates)
Plan: 5 of 5 complete (00-01 + 00-02 + 00-03 + 00-04 + 00-05 landed; awaiting gsd-verifier)
Status: Wave 3 complete — Phase 0 EXECUTION-COMPLETE. Strict server-authoritative onboarding wizard composing all four prior plans landed; ONBOARD-01..05 satisfied; enter_main_app chokepoint refuses MainAppShell unless disclaimer + demo-broker columns are non-null; router.test.tsx (3 tests) is the gate proof. Phase 0 ready for gsd-verifier sign-off.
Last activity: 2026-04-19 — Plan 00-05 landed (2 atomic commits: backend onboarding state machine + Tauri commands; frontend OnboardingRouter + 5 wizard screens + chokepoint test; 69/69 workspace tests + 2 ignored, +23 from Plan 04's 46; 6/6 Vitest tests + 3 router chokepoint, +3 from baseline 3; bundled sample fixture + new placeholder_backtest_runs migration)

Progress: [█████░░░░░] 50%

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

### Pending Todos

- COMPL-05 EULA review awaiting Compliance + Legal sign-off at `.planning/compliance/metaeditor-eula-review.md` — must close before Phase 3 GEN-09 ships.
- Disclaimer copy in `phalanx/resources/disclaimer/v1.md` is a placeholder; final wording awaits Compliance review at Phase 0 sign-off.
- Pre-existing `result_large_err` (6) + `derivable_impls` (2) clippy warnings in `phalanx-app` — CI-blocking under `--all-targets -D warnings`. Box the large error variants or shrink `MethodologyError`; replace manual `impl Default for {Config, ScoringConfig}` with `#[derive(Default)]`.

### Blockers/Concerns

- COMPL-05 (MetaEditor auto-compile EULA review) template ready; awaits human Compliance + Legal sign-off before Phase 3 GEN-09 can ship.
- Five-broker `.htm` fixture acquisition strategy not yet specified — Phase 1 hard gate; should be resolved during Phase 0 or Phase 1 prep.
- Tera vs askama template-engine decision is open — STACK.md prefers askama (compile-time), ARCHITECTURE.md prefers Tera (runtime-editable). Plan 03 picked Tera (workspace dep); decision effectively settled, document.
- Non-US compliance posture (UK FCA, EU MiFID II, APAC ASIC/MAS) not researched — required before any non-US release; surface in Phase 6 sign-off.

## Session Continuity

Last session: 2026-04-19
Stopped at: Plan 00-05 landed (Wave 3 closed — Phase 0 EXECUTION-COMPLETE). 69/69 workspace tests green + 2 ignored (was 46; +23 across compliance_log + placeholder_backtest_runs + mt4_discovery + onboarding integration). 6/6 Vitest tests green (was 3; +3 router chokepoint). Two atomic commits: f8b47ff (Task 1: server-authoritative onboarding state machine + Tauri commands; 22 files) + 366e867 (Task 2: OnboardingRouter + 5 wizard screens + chokepoint test + Playwright; 14 files). ONBOARD-01..05 satisfied end-to-end (ONBOARD-04 phase-split honoured: Phase 0 stub + Phase 4 enforcement gate). Phase 0 ready for gsd-verifier sign-off.
Resume file: None
