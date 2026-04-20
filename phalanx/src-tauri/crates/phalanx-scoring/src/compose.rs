//! Composite score computation.
//!
//! This module owns the weighted combination of the six metric dimensions
//! into a single IS score, plus the OOS-degradation penalty in Tournament
//! mode. The public entry point is `score_report`.
//!
//! ## Scoring stages (in order)
//!
//! 1. Structural risk filter (BEFORE metrics -- non-negotiable per SCORE-04)
//! 2. 200-trade gate (Tournament mode only)
//! 3. Compute metric values from the equity curve + trades
//! 4. Weighted combination into IS score
//! 5. Apply OOS-degradation if Tournament mode

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use phalanx_domain::backtest::BacktestReport;

use crate::{
    breakdown::{ComponentMetrics, ScoreBreakdown, ScoreOutcome},
    metrics,
    structural_risk::run_structural_filter,
    tail_risk,
    version::SCORING_FORMULA_VERSION,
};

// ─── Submission mode ──────────────────────────────────────────────────

/// How a backtest was submitted -- determines whether OOS-degradation
/// penalty is applied and whether the structural risk filter blocks scoring.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum SubmissionMode {
    /// Lab mode -- no IS/OOS split, no OOS-degradation penalty.
    /// Structural risk filter still runs but does NOT block scoring.
    Lab,
    /// Tournament mode -- explicit IS+OOS split required.
    /// `oos_drop_ratio = (is_score - oos_score) / is_score.max(1e-9)`.
    /// Structural risk filter BLOCKS scoring if it fails.
    Tournament {
        is_window: (NaiveDateTime, NaiveDateTime),
        oos_window: (NaiveDateTime, NaiveDateTime),
        oos_drop_ratio: f64,
    },
}

// ─── Scoring weights ─────────────────────────────────────────────────

/// Component weights for the composite scoring formula.
///
/// Redefined here (not imported from the host's `config::ScoringWeights`)
/// so `phalanx-scoring` stays pure and dependency-free. The host crate
/// implements `From<crate::config::ScoringWeights>` for this type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ScoringWeights {
    pub log_r2: f64,
    pub sharpe: f64,
    pub sortino: f64,
    pub calmar: f64,
    pub ulcer: f64,
    pub monthly_consistency: f64,
    pub tail_risk_penalty: f64,
    pub oos_degradation_penalty: f64,
}

// ─── Minimum trades constant ──────────────────────────────────────────

/// Minimum number of round-trip trades required to score in Tournament mode.
pub const MIN_TOURNAMENT_TRADES: u32 = 200;

// ─── Composite score computation ─────────────────────────────────────

/// Compute the weighted IS composite score.
///
/// Missing (None) components renormalise the weights proportionally so
/// the sum of weights for present components always equals the total
/// declared weight. The tail-risk penalty is subtracted after weighting.
///
/// The result is clamped to `>= 0.0` so a heavy penalty never produces a
/// negative score (which would violate the monotonicity invariant).
pub fn compose_weighted(metrics: &ComponentMetrics, weights: &ScoringWeights) -> f64 {
    // Map each Option<f64> metric to its (weight, value) pair
    // using normalised versions clamped to [0, 1]
    let candidates: Vec<(f64, f64)> = vec![
        (weights.log_r2, metrics.log_r2.map(|v| v.clamp(0.0, 1.0))),
        (weights.sharpe, metrics.sharpe.map(normalise_sharpe)),
        (weights.sortino, metrics.sortino.map(normalise_sharpe)),
        (weights.calmar, metrics.calmar.map(normalise_calmar)),
        (weights.ulcer, metrics.ulcer.map(normalise_ulcer)),
        (
            weights.monthly_consistency,
            metrics.monthly_consistency.map(|v| v.clamp(0.0, 1.0)),
        ),
    ]
    .into_iter()
    .filter_map(|(w, opt_v)| opt_v.map(|v| (w, v)))
    .collect();

    if candidates.is_empty() {
        return 0.0;
    }

    let total_weight: f64 = candidates.iter().map(|(w, _)| w).sum();
    if total_weight < 1e-12 {
        return 0.0;
    }

    let weighted_sum: f64 = candidates.iter().map(|(w, v)| w * v).sum();
    let raw = weighted_sum / total_weight;

    // Subtract tail-risk penalty (weighted)
    let penalty = metrics.tail_risk_penalty * weights.tail_risk_penalty;

    (raw - penalty).max(0.0)
}

/// Normalise Sharpe/Sortino from a raw ratio to [0, 1].
/// Maps 0 -> 0, positive ratios -> (0, 1) via `ratio / (1 + ratio)`.
fn normalise_sharpe(raw: f64) -> f64 {
    if raw <= 0.0 {
        return 0.0;
    }
    (raw / (1.0 + raw)).clamp(0.0, 1.0)
}

/// Normalise Calmar ratio to [0, 1].
fn normalise_calmar(raw: f64) -> f64 {
    if raw <= 0.0 {
        return 0.0;
    }
    (raw / (1.0 + raw)).clamp(0.0, 1.0)
}

/// Normalise Ulcer Index to [0, 1] (inverted -- lower ulcer is better).
/// Maps 0 -> 1.0, large -> approaching 0.
fn normalise_ulcer(raw: f64) -> f64 {
    if raw <= 0.0 {
        return 1.0;
    }
    (1.0 / (1.0 + raw)).clamp(0.0, 1.0)
}

// ─── Public entry point ───────────────────────────────────────────────

/// Compute the composite score for a backtest report.
///
/// ## Stages (in order)
///
/// 1. **Structural risk filter** -- runs BEFORE any metric computation.
///    In Tournament mode: failing filter -> `RejectedStructural`.
///    In Lab mode: failing filter -> `Scored` with `structural_filter.passed = false`.
/// 2. **200-trade gate** (Tournament only) -> `RejectedTradeCount`.
/// 3. **Metric computation** -- the six dimensions.
/// 4. **IS score** via `compose_weighted`.
/// 5. **OOS-degradation** if Tournament mode -- clamp oos_drop_ratio to [0, 0.5].
pub fn score_report(
    report: &BacktestReport,
    weights: &ScoringWeights,
    mode: SubmissionMode,
) -> ScoreOutcome {
    let is_tournament = matches!(mode, SubmissionMode::Tournament { .. });

    // ── Stage 1: structural risk filter (MUST run first) ─────────────
    let filter = run_structural_filter(report);

    if !filter.passed && is_tournament {
        return ScoreOutcome::RejectedStructural {
            filter,
            formula_version: SCORING_FORMULA_VERSION,
        };
    }

    // ── Stage 2: 200-trade gate (Tournament only) ────────────────────
    let round_trip_count = report
        .trades
        .iter()
        .filter(|t| matches!(t, phalanx_domain::backtest::Trade::RoundTrip { .. }))
        .count() as u32;

    if is_tournament && round_trip_count < MIN_TOURNAMENT_TRADES {
        return ScoreOutcome::RejectedTradeCount {
            count: round_trip_count,
            threshold: MIN_TOURNAMENT_TRADES,
            formula_version: SCORING_FORMULA_VERSION,
        };
    }

    // ── Stage 3: compute metric values ───────────────────────────────
    let equity = &report.equity_points;
    let trades = &report.trades;
    let summary = &report.summary;

    let component_metrics = ComponentMetrics {
        log_r2: metrics::log_r2(equity),
        sharpe: metrics::sharpe(equity),
        sortino: metrics::sortino(equity),
        calmar: metrics::calmar(equity, summary),
        ulcer: metrics::ulcer_index(equity),
        monthly_consistency: metrics::monthly_consistency(trades),
        tail_risk_penalty: tail_risk::penalty(trades, summary.maximal_drawdown_pct),
    };

    // ── Stage 4: IS score ────────────────────────────────────────────
    let is_score = compose_weighted(&component_metrics, weights);

    // ── Stage 5: OOS-degradation (Tournament only) ───────────────────
    let final_score = match &mode {
        SubmissionMode::Lab => is_score,
        SubmissionMode::Tournament { oos_drop_ratio, .. } => {
            // Clamp oos_drop_ratio to [0, 0.5] so the penalty is bounded.
            // A ratio of 0.5 means the OOS score was half the IS score;
            // we cap at 0.5 so even a catastrophic OOS still returns half
            // the IS score (monotonicity invariant).
            let clamped = oos_drop_ratio.clamp(0.0, 0.5);
            is_score * (1.0 - clamped)
        }
    };

    ScoreOutcome::Scored {
        breakdown: ScoreBreakdown {
            metrics: component_metrics,
            weights: weights.clone(),
            structural_filter: filter,
            is_score,
            final_score,
            formula_version: SCORING_FORMULA_VERSION,
        },
    }
}
