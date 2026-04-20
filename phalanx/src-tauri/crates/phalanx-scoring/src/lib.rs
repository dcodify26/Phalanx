//! Composite scoring engine for Phalanx.
//!
//! Pure-domain crate: no I/O, no tokio, no sqlx, no tauri.
//! Consumes `BacktestReport` and produces `ScoreBreakdown`.

#![forbid(unsafe_code)]

pub use phalanx_domain::backtest::BacktestReport;

pub mod breakdown;
pub mod compose;
pub mod error;
pub mod metrics;
pub mod structural_risk;
pub mod tail_risk;
pub mod version;

pub use version::SCORING_FORMULA_VERSION;
pub use breakdown::{ComponentMetrics, ScoreBreakdown, ScoreOutcome};
pub use compose::{
    compose_weighted, score_report, ScoringWeights, SubmissionMode, MIN_TOURNAMENT_TRADES,
};
pub use structural_risk::{
    run_structural_filter, RiskFilterCheck, RiskFilterReport,
};
