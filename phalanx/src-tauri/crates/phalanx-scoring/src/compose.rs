//! Composite score computation.
//!
//! Plan 02-02 fills the real implementation. This module defines the
//! PUBLIC CONTRACT types that Plan 02-03 (tournament engine) depends on.
//! Do NOT change the type signatures here without coordinating with
//! both plans.
//!
//! ## Phase 2 stub
//!
//! `score_report` returns a zeroed breakdown so Plan 02-03's integration
//! tests can wire the full pipeline without Plan 02-02 being complete.
//! Plan 02-02 OVERWRITES this file with the real implementation.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::structural_risk::RiskFilterReport;

/// How a backtest was submitted — determines whether OOS-degradation
/// penalty is applied and whether the structural risk filter blocks scoring.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum SubmissionMode {
    /// Lab mode — no IS/OOS split, no OOS-degradation penalty.
    Lab,
    /// Tournament mode — explicit IS+OOS split required.
    Tournament {
        is_window: (NaiveDateTime, NaiveDateTime),
        oos_window: (NaiveDateTime, NaiveDateTime),
        oos_drop_ratio: f64,
    },
}

/// Breakdown of the composite score into its component dimensions.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct ScoreBreakdown {
    /// Final composite score [0.0, 1.0].
    pub final_score: f64,
    pub log_r2: f64,
    pub sharpe: f64,
    pub sortino: f64,
    pub calmar: f64,
    pub ulcer: f64,
    pub monthly_consistency: f64,
    pub tail_risk: f64,
    pub oos_degradation: f64,
    pub formula_version: u32,
}

/// Outcome of `score_report`.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum ScoreOutcome {
    Scored { breakdown: ScoreBreakdown },
    RejectedStructural {
        filter: RiskFilterReport,
        formula_version: u32,
    },
    RejectedTradeCount {
        count: u32,
        threshold: u32,
        formula_version: u32,
    },
}

/// Compute the composite score for a backtest report.
///
/// Plan 02-02 stub — returns a zeroed breakdown.
/// **This function MUST be replaced by Plan 02-02.**
pub fn score_report(
    _report: &phalanx_domain::backtest::SummaryMetrics,
    _mode: SubmissionMode,
) -> ScoreOutcome {
    ScoreOutcome::Scored {
        breakdown: ScoreBreakdown {
            final_score: 0.0,
            log_r2: 0.0,
            sharpe: 0.0,
            sortino: 0.0,
            calmar: 0.0,
            ulcer: 0.0,
            monthly_consistency: 0.0,
            tail_risk: 0.0,
            oos_degradation: 0.0,
            formula_version: crate::SCORING_FORMULA_VERSION,
        },
    }
}
