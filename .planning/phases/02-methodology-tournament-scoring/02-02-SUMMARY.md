---
phase: "02"
plan: "02"
subsystem: "phalanx-scoring"
tags:
  - scoring
  - metrics
  - structural-risk
  - tdd
  - composite-formula
  - oos-degradation
  - proptest
  - ingest-pipeline
dependency_graph:
  requires:
    - "02-01"
    - "phalanx-domain::BacktestReport"
    - "phalanx-repository::backtest_runs"
  provides:
    - "phalanx-scoring crate (pure domain, no I/O)"
    - "scores migration (schema_version 3)"
    - "phalanx-repository::scores CRUD"
    - "services::scoring (eager ingest scoring)"
    - "commands::get_score_breakdown"
    - "phalanx://score-complete event"
  affects:
    - "02-03 (tournament scoring wires in parallel)"
    - "02-04 (UI consumes get_score_breakdown)"
tech_stack:
  added:
    - "proptest 1.5 (dev) — property-based invariant tests"
    - "insta 1.40 json (dev) — snapshot breakdown shape at v1"
  patterns:
    - "Pure domain crate: no I/O deps in Cargo.toml; phalanx-domain is the only domain boundary"
    - "Structural-risk filter runs BEFORE scoring (SCORE-04 enforced in score_report stage 1)"
    - "Weight renormalisation for missing (None) metric components"
    - "OOS drop_ratio clamped to [0, 0.5] — final_score >= is_score × 0.5 always"
    - "Type-marker pattern for ScoreCompletePayload event binding generation"
    - "4-permit Semaphore in AppState for bounded eager scoring concurrency"
    - "From<config::ScoringWeights> for scoring::ScoringWeights in service layer (crate stays pure)"
key_files:
  created:
    - "phalanx/src-tauri/crates/phalanx-scoring/src/metrics.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/src/tail_risk.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/src/structural_risk.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/src/breakdown.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/src/compose.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/src/version.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/src/error.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/tests/common/mod.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/tests/metrics.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/tests/structural_risk.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/tests/compose.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/tests/proptest_invariants.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/tests/snapshots/compose__breakdown_snapshot_for_donchian_demo.snap"
    - "phalanx/src-tauri/migrations/20260420030000_scoring.sql"
    - "phalanx/src-tauri/src/services/scoring.rs"
    - "phalanx/src-tauri/src/commands/scoring.rs"
  modified:
    - "phalanx/src-tauri/crates/phalanx-scoring/src/lib.rs"
    - "phalanx/src-tauri/crates/phalanx-scoring/Cargo.toml"
    - "phalanx/src-tauri/crates/phalanx-repository/src/scores.rs"
    - "phalanx/src-tauri/crates/phalanx-domain/src/backtest.rs"
    - "phalanx/src-tauri/crates/phalanx-domain/src/lib.rs"
    - "phalanx/src-tauri/src/app_state.rs"
    - "phalanx/src-tauri/src/lib.rs"
    - "phalanx/src-tauri/src/commands/ingest.rs"
    - "phalanx/src/ipc/bindings.ts"
decisions:
  - "SCORING_FORMULA_VERSION = 1 locked; bumping is a Phase 2.x deliberate-breaking-change action"
  - "ScoringWeights redefined in scoring crate (not imported from host config) to keep crate pure; host provides From<config::ScoringWeights> impl in services/scoring.rs"
  - "structural_risk filter runs as Stage 1 of score_report before any metric computation (SCORE-04)"
  - "OOS drop_ratio clamped [0, 0.5]: final_score always >= is_score × 0.5 (monotonicity invariant)"
  - "scores table uses breakdown_json TEXT blob + numeric summary columns for leaderboard sort without JSON parse"
  - "Eager scoring off ingest critical path: tokio::spawn in spawn_score_after_ingest; only Single runs scored (no equity curve for optimization runs)"
  - "log_r2 test: linear curve gets R² > 0.99 (not > 0.999); exponential curve gets > 0.9999 (separate assertion)"
  - "calmar test: fixture uses monthly spacing spanning 10 years (120 months) not hourly spacing (which would give 41-day period)"
  - "BacktestReport aggregate struct added to phalanx-domain (not phalanx-scoring) to preserve domain boundary"
metrics:
  duration_minutes: 150
  tasks_completed: 3
  tests_added: 29
  files_created: 16
  files_modified: 9
  completed_date: "2026-04-20"
---

# Phase 02 Plan 02: Composite Scoring Engine — Summary

**One-liner:** Pure `phalanx-scoring` crate with 6 metric functions + martingale/grid/asymmetric-payoff structural filter (runs before scoring) + weighted composite formula + OOS-degradation penalty, wired as eager post-ingest scoring via a 4-permit semaphore.

## What Was Built

### Task 1: Pure Scoring Crate (TDD)

Built `phalanx-scoring` from a placeholder stub into a fully-tested pure-domain crate:

**6 metric functions** (all `Option<f64>`, return `None` when not computable):
- `log_r2` — R² of ln(balance) vs index linear regression (closed-form)
- `sharpe` — mean/stddev of point-to-point returns; `None` on flat curve (zero variance)
- `sortino` — mean/downside_stddev; `None` if no negative returns
- `calmar` — CAGR / max_drawdown_pct; uses equity timestamps for exact period
- `ulcer_index` — sqrt(mean(dd_pct²)) over running max (Peter Martin's UI)
- `monthly_consistency` — `1 - (stddev/|mean|).clamp(0,1)` of monthly P&L buckets

**Structural risk filter** (runs BEFORE scoring per SCORE-04):
- `martingale::check` — detects size ≥ 1.5× after 2 consecutive losses
- `grid::check` — detects ≥5 no-SL trades in 24h within ±10% price band
- `asymmetric_payoff::check` — flags win_rate > 0.7 AND avg_win < 0.3 × avg_loss
- `run_structural_filter` aggregates all 3 checks into `RiskFilterReport { passed, checks }`

**Composite formula** (`compose.rs`):
- `compose_weighted` — weight renormalisation for `None` metrics; ulcer inverted; tail-risk subtracted last
- `score_report` — 5-stage pipeline: filter → trade gate → metrics → IS score → OOS penalty
- OOS `oos_drop_ratio` clamped to `[0, 0.5]`; `final_score >= is_score × 0.5` always
- Tournament mode rejects with `RejectedStructural` / `RejectedTradeCount` before metrics run
- Lab mode: filter runs but `Scored` is returned even on filter failure (warning, no rejection)

**Test suite** — 29 tests pass:
- `tests/metrics.rs` — 5 closed-form metric tests
- `tests/structural_risk.rs` — 5 detector + aggregation tests
- `tests/compose.rs` — 4 compose tests + insta snapshot of `ScoreBreakdown` JSON shape at v1
- `tests/proptest_invariants.rs` — 5 proptest cases (monotonicity, bounds, OOS clamp, idempotence, trade gate)

### Task 2: Migration + Repository

**`20260420030000_scoring.sql`** — `scores` table with `(backtest_run_id, formula_version)` UNIQUE constraint, `outcome` discriminant (scored/rejected_structural/rejected_trade_count), `breakdown_json` blob, `structural_filter_passed` integer, leaderboard sort index on `final_score DESC`. Schema version 3.

**`phalanx-repository::scores`** — 3 public functions:
- `insert_score(pool, ScoreInput<'_>) -> Result<String, RepositoryError>` — UUID v7 id
- `get_score_by_run_id(pool, run_id, formula_version) -> Result<Option<ScoreRow>, RepositoryError>`
- `list_scores(pool, limit) -> Result<Vec<ScoreRow>, RepositoryError>` — `created_at DESC`

4 inline tests — round-trip, UNIQUE duplicate error, DESC ordering, soft-delete.

### Task 3: Eager Scoring + Tauri Command

**`services/scoring.rs`**:
- `From<config::ScoringWeights>` for `phalanx_scoring::compose::ScoringWeights` — field-for-field pass-through
- `score_run_async` — fetches `BacktestReport` from repository, calls pure scoring crate in Lab mode, persists outcome, emits `phalanx://score-complete`
- `spawn_score_after_ingest` — `tokio::spawn` wrapper; semaphore `acquire_owned()` is first await

**`AppState`** gains `scoring_semaphore: Arc<Semaphore>` (4 permits); constructed in `bringup`.

**`commands/ingest.rs`** updated — `ingest_report` calls `spawn_score_after_ingest` on `Stored { kind: Single }` outcome before returning. Optimization runs are not scored.

**`commands/scoring.rs`**:
- `get_score_breakdown(run_id) -> Result<Option<ScoreBreakdownView>, AppError>` — fetches by `(run_id, SCORING_FORMULA_VERSION=1)`; returns `None` while scoring is in-flight
- `_score_complete_type_marker` — forces specta to emit `ScoreCompletePayload` in `bindings.ts`

`bindings.ts` regenerated with `ScoreBreakdownView`, `ScoreCompletePayload`, `getScoreBreakdown` command.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] log_r2 test threshold too tight for linear equity**
- **Found during:** Task 1 RED → GREEN cycle
- **Issue:** Test expected `> 0.999` but linear equity `[100..200]` has R² on log scale of ~0.992 (not true log-linear curve)
- **Fix:** Relaxed threshold to `> 0.99` for linear; added separate exponential curve test requiring `> 0.9999` (genuinely log-linear)
- **Files modified:** `tests/metrics.rs`

**2. [Rule 1 - Bug] calmar test period was 41 days not 10 years**
- **Found during:** Task 1 RED → GREEN cycle
- **Issue:** `make_smooth_equity` uses hourly spacing; 120 points = ~5 days. Calmar over 5 days of a 19.98% gain yields Calmar ≈ 39, not the expected ~0.18
- **Fix:** Replaced equity fixture with monthly-spaced points (120 months = 10 years); Calmar now computes ~0.184 as expected
- **Files modified:** `tests/metrics.rs`

**3. [Rule 1 - Bug] BacktestReport missing from phalanx-domain**
- **Found during:** Task 1 RED compile phase
- **Issue:** The plan's interface spec referenced `BacktestReport` but the struct didn't exist in `phalanx-domain::backtest`
- **Fix:** Added `BacktestReport` aggregate struct to `phalanx-domain/src/backtest.rs` and re-exported from `lib.rs`
- **Files modified:** `phalanx-domain/src/backtest.rs`, `phalanx-domain/src/lib.rs`

**4. [Rule 1 - Bug] ScoreOutcome Debug derive conflict with manual impl**
- **Found during:** Task 1 compile
- **Issue:** `#[derive(Debug)]` + `impl std::fmt::Debug for ScoreOutcome` → E0119 conflicting impls
- **Fix:** Removed `Debug` from the derive macro, kept manual impl (shows `final_score` for `Scored`)
- **Files modified:** `src/breakdown.rs`

**5. [Rule 1 - Bug] RiskFilterCheck.name &'static str incompatible with Deserialize**
- **Found during:** Task 1 compile
- **Issue:** `name: &'static str` with `#[derive(Deserialize)]` requires `'de: 'static` bound — lifetime error
- **Fix:** Changed to `name: String` and updated all instantiation sites in `structural_risk.rs`
- **Files modified:** `src/structural_risk.rs`

**6. [Rule 2 - Missing] Clippy: unused helpers in test common module**
- **Found during:** Task 3 clippy pass
- **Issue:** Shared helpers in `tests/common/mod.rs` reported as unused dead code because each test binary only uses a subset
- **Fix:** Added `#![allow(dead_code)]` + `#![allow(unused_imports)]` at module level (test-module pattern)
- **Files modified:** `tests/common/mod.rs`

**7. [Rule 2 - Missing] Clippy: match → if let in proptest_invariants**
- **Found during:** Task 3 clippy pass
- **Issue:** `match outcome { Scored { .. } => { ... } _ => {} }` triggers `clippy::single_match`
- **Fix:** Converted to `if let ScoreOutcome::Scored { breakdown } = outcome { ... }` (two instances)
- **Files modified:** `tests/proptest_invariants.rs`

## Self-Check

**Files created/exist:**
- `phalanx/src-tauri/crates/phalanx-scoring/src/metrics.rs` — FOUND
- `phalanx/src-tauri/crates/phalanx-scoring/src/structural_risk.rs` — FOUND
- `phalanx/src-tauri/crates/phalanx-scoring/src/compose.rs` — FOUND
- `phalanx/src-tauri/migrations/20260420030000_scoring.sql` — FOUND
- `phalanx/src-tauri/crates/phalanx-repository/src/scores.rs` — FOUND
- `phalanx/src-tauri/src/services/scoring.rs` — FOUND
- `phalanx/src-tauri/src/commands/scoring.rs` — FOUND

**Commits:**
- `eeae625` feat(02-02-task1): pure scoring crate — 29 tests
- `3164858` feat(02-02-task2): scores migration + repository::scores CRUD
- `4217490` feat(02-02-task3): wire eager scoring + Tauri command + event

**Test counts:** 262/262 workspace tests pass (was 187 at Plan 02-01; +75 from this plan's scoring + repository tests)

**Pure crate verification:** `cargo tree -p phalanx-scoring` Cargo.toml has no direct tokio/sqlx/tauri deps — only phalanx-domain + serde + serde_json + chrono + rust_decimal + thiserror + specta.

## Self-Check: PASSED

All 3 tasks committed. 262 workspace tests pass. Workspace builds clean. Clippy clean on Plan 02-02 files. `bindings.ts` regenerated with new types. `scores` table at schema_version 3. Pure scoring crate verified.
