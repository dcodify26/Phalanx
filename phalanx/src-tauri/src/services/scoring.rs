//! Scoring service (Plan 02-02 Task 3).
//!
//! Eager scoring on ingest — every stored `Single` backtest run is scored
//! asynchronously off the ingest critical path, bounded by a 4-permit
//! Tokio semaphore in `AppState`.
//!
//! ## Flow
//!
//! ```text
//!   services::ingest::run → spawn_score_after_ingest(app, run_id)
//!                                    │
//!                                    ▼   (tokio::spawn — off ingest path)
//!                          score_run_async(state, run_id)
//!                                    │
//!                     ┌─────────────▼─────────────┐
//!                     │ semaphore.acquire()        │  4-permit bounded concurrency
//!                     │ backtest_runs::get_by_id   │  fetch trades + equity JSON
//!                     │ reconstruct BacktestReport │
//!                     │ phalanx_scoring::score_report │  pure crate, no I/O
//!                     │ scores::insert_score       │  persist outcome
//!                     │ app.emit(score-complete)   │  TanStack Query invalidation
//!                     └────────────────────────────┘
//! ```
//!
//! ## Lab-only for Plan 02-02
//!
//! Tournament-mode scoring (IS+OOS split, WFO runner) lives in Plan 02-03.
//! All scoring here uses `SubmissionMode::Lab` so the eager path is always
//! safe to run without a configured IS/OOS window.

use std::sync::Arc;

use tauri::{AppHandle, Emitter};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use phalanx_domain::backtest::{BacktestReport, Mt4Build};
use phalanx_scoring::{
    compose::{score_report, ScoringWeights as ScoringWeightsDomain, SubmissionMode},
    ScoreOutcome,
};

use crate::error::AppError;

// ─── From config weights ─────────────────────────────────────────────

impl From<crate::config::ScoringWeights> for ScoringWeightsDomain {
    fn from(w: crate::config::ScoringWeights) -> Self {
        ScoringWeightsDomain {
            log_r2: w.log_r2,
            sharpe: w.sharpe,
            sortino: w.sortino,
            calmar: w.calmar,
            ulcer: w.ulcer,
            monthly_consistency: w.monthly_consistency,
            tail_risk_penalty: w.tail_risk_penalty,
            oos_degradation_penalty: w.oos_degradation_penalty,
        }
    }
}

// ─── Event payload ───────────────────────────────────────────────────

/// Emitted on `phalanx://score-complete` when eager scoring finishes.
/// The frontend's TanStack Query listener invalidates the run list so
/// the leaderboard score column populates without polling.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct ScoreCompletePayload {
    /// The backtest run that was scored.
    pub run_id: String,
    /// The newly-created score row id.
    pub score_id: String,
    /// `true` if structural filter passed, `false` if failed.
    pub structural_filter_passed: bool,
}

/// Tauri event name for score-complete notifications.
pub const SCORE_COMPLETE_EVENT: &str = "phalanx://score-complete";

// ─── Core async scoring function ────────────────────────────────────

/// Fetch the BacktestReport, score it in Lab mode, persist the outcome,
/// emit the score-complete event, and return the new score row id.
///
/// This function acquires the semaphore permit BEFORE doing any work —
/// the semaphore lives in `AppState` and is shared across all concurrent
/// calls, so at most 4 runs score concurrently.
///
/// The permit is held for the duration of the scoring work and released
/// automatically when the `OwnedSemaphorePermit` drops at the end of
/// this function.
pub async fn score_run_async(
    app: AppHandle,
    db: sqlx::SqlitePool,
    config: crate::config::Config,
    semaphore: Arc<Semaphore>,
    run_id: String,
) -> Result<String, AppError> {
    // ── Semaphore acquisition (bounded concurrency) ──────────────────
    let _permit: OwnedSemaphorePermit = semaphore
        .acquire_owned()
        .await
        .map_err(|e| AppError::Scoring(format!("semaphore closed: {e}")))?;

    // ── Fetch the stored run ─────────────────────────────────────────
    let row = phalanx_repository::backtest_runs::get_by_id(&db, &run_id)
        .await?
        .ok_or_else(|| AppError::Scoring(format!("run_id not found: {run_id}")))?;

    // ── Reconstruct BacktestReport from the repository row ───────────
    // The repository row stores locale, mt4_build, and broker_label as
    // decoded domain types already; we only need to reassemble the aggregate.
    let report = BacktestReport {
        source_path: row.source_path,
        source_hash: row.source_hash,
        encoding: row.encoding,
        locale: row.locale,
        mt4_build: match row.mt4_build {
            Some(n) => Mt4Build::Known { build: n },
            None => Mt4Build::Unknown,
        },
        broker_label: row.broker_label,
        summary: row.header,
        trades: row.trades,
        equity_points: row.equity_points,
    };

    // ── Run the pure scoring crate ───────────────────────────────────
    let weights: ScoringWeightsDomain = config.scoring.weights.into();
    let outcome: ScoreOutcome = score_report(&report, &weights, SubmissionMode::Lab);

    // ── Serialise the outcome and extract summary fields ─────────────
    let breakdown_json = serde_json::to_string(&outcome)?;

    let (is_score, final_score, outcome_str, structural_filter_passed) = match &outcome {
        ScoreOutcome::Scored { breakdown } => (
            Some(breakdown.is_score),
            Some(breakdown.final_score),
            "scored",
            Some(breakdown.structural_filter.passed),
        ),
        ScoreOutcome::RejectedStructural { filter, .. } => {
            (None, None, "rejected_structural", Some(filter.passed))
        }
        ScoreOutcome::RejectedTradeCount { .. } => (None, None, "rejected_trade_count", None),
    };

    let sfp = structural_filter_passed.unwrap_or(false);

    // ── Persist the score row ────────────────────────────────────────
    let score_id = phalanx_repository::scores::insert_score(
        &db,
        phalanx_repository::scores::ScoreInput {
            backtest_run_id: &run_id,
            formula_version: phalanx_scoring::SCORING_FORMULA_VERSION,
            mode: "lab",
            outcome: outcome_str,
            is_score,
            final_score,
            breakdown_json: &breakdown_json,
            structural_filter_passed,
        },
    )
    .await?;

    // ── Emit score-complete event (TanStack Query invalidation) ──────
    if let Err(e) = app.emit(
        SCORE_COMPLETE_EVENT,
        &ScoreCompletePayload {
            run_id: run_id.clone(),
            score_id: score_id.clone(),
            structural_filter_passed: sfp,
        },
    ) {
        tracing::warn!(error = %e, run_id = %run_id, "failed to emit score-complete event");
    }

    tracing::info!(
        run_id = %run_id,
        score_id = %score_id,
        outcome = outcome_str,
        "score_run_async complete"
    );

    Ok(score_id)
}

// ─── Fire-and-forget spawner ─────────────────────────────────────────

/// Spawn eager scoring off the ingest critical path.
///
/// Wraps `score_run_async` in a `tokio::spawn` so the ingest command
/// returns to the frontend immediately. Scoring failures are logged
/// but do NOT propagate to the caller — the run was already persisted
/// successfully.
///
/// Only fires for `StoredKind::Single` runs (optimization runs have no
/// equity curve to score). The caller is responsible for the kind check.
pub fn spawn_score_after_ingest(
    app: &AppHandle,
    db: sqlx::SqlitePool,
    config: crate::config::Config,
    semaphore: Arc<Semaphore>,
    run_id: String,
) {
    let app = app.clone();
    tokio::spawn(async move {
        match score_run_async(app, db, config, semaphore, run_id.clone()).await {
            Ok(score_id) => {
                tracing::debug!(run_id = %run_id, score_id = %score_id, "eager scoring complete");
            }
            Err(e) => {
                tracing::error!(error = %e, run_id = %run_id, "eager scoring failed");
            }
        }
    });
}
