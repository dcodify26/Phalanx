//! Score breakdown and outcome types.
//!
//! These are the UI-facing types that the Tauri command `get_score_breakdown`
//! returns to the frontend. They are `specta::Type` so they cross IPC as
//! typed TypeScript definitions.

use serde::{Deserialize, Serialize};

use crate::{
    compose::ScoringWeights,
    structural_risk::RiskFilterReport,
};

// ─── Component metrics ────────────────────────────────────────────────

/// The six raw metric values computed from the equity curve + trades.
///
/// Each is `Option<f64>` because the metric may not be computable
/// (e.g. Sharpe on a flat curve, Calmar with zero drawdown). The
/// `compose_weighted` function renormalises the weights for missing
/// components so the final score remains in a meaningful range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ComponentMetrics {
    pub log_r2: Option<f64>,
    pub sharpe: Option<f64>,
    pub sortino: Option<f64>,
    pub calmar: Option<f64>,
    pub ulcer: Option<f64>,
    pub monthly_consistency: Option<f64>,
    /// Raw tail-risk penalty value (before weight multiplication).
    pub tail_risk_penalty: f64,
}

// ─── Score breakdown ──────────────────────────────────────────────────

/// Full breakdown of a composite score — one row in the UI's score detail panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ScoreBreakdown {
    /// The six raw metric values.
    pub metrics: ComponentMetrics,
    /// The weights used to combine the metrics (snapshot from config at score time).
    pub weights: ScoringWeights,
    /// Structural risk filter result (pass/fail + per-check details).
    pub structural_filter: RiskFilterReport,
    /// In-sample composite score before OOS-degradation (= final_score in Lab mode).
    pub is_score: f64,
    /// Final composite score after OOS-degradation penalty.
    pub final_score: f64,
    /// Formula version used to produce this score.
    pub formula_version: u32,
}

// ─── Score outcome ────────────────────────────────────────────────────

/// Outcome of `score_report`. The UI renders different detail panels
/// per variant.
#[derive(Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum ScoreOutcome {
    /// Scoring succeeded -- carries the full breakdown.
    Scored { breakdown: ScoreBreakdown },
    /// Structural risk filter blocked scoring (Tournament mode only).
    /// In Lab mode a failing filter still produces `Scored` with
    /// `breakdown.structural_filter.passed = false`.
    RejectedStructural {
        filter: RiskFilterReport,
        formula_version: u32,
    },
    /// Trade count below the 200-trade minimum (Tournament mode only).
    RejectedTradeCount {
        count: u32,
        threshold: u32,
        formula_version: u32,
    },
}

impl std::fmt::Debug for ScoreOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Scored { breakdown } => {
                write!(f, "Scored {{ final_score: {:.4} }}", breakdown.final_score)
            }
            Self::RejectedStructural { filter, formula_version } => {
                write!(
                    f,
                    "RejectedStructural {{ formula_version: {formula_version}, \
                     failed_checks: {:?} }}",
                    filter.checks.iter().filter(|c| !c.passed).map(|c| c.name.clone()).collect::<Vec<_>>()
                )
            }
            Self::RejectedTradeCount { count, threshold, formula_version } => {
                write!(
                    f,
                    "RejectedTradeCount {{ count: {count}, threshold: {threshold}, \
                     formula_version: {formula_version} }}"
                )
            }
        }
    }
}
