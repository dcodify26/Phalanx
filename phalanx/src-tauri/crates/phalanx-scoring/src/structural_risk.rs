//! Structural risk filter — runs BEFORE scoring to block martingale,
//! grid, and other position-sizing patterns that produce artificially
//! smooth equity curves until catastrophic failure.
//!
//! Plan 02-02 fills the real implementation. This module provides the
//! PUBLIC CONTRACT types that Plan 02-03 (tournament gate) depends on.
//!
//! **This module MUST be replaced by Plan 02-02 before any test that
//! requires real structural-risk detection passes.**

use serde::{Deserialize, Serialize};

/// One named check within the structural risk filter.
///
/// Plan 02-02 populates `name` (check identifier) and `details`
/// (human-readable explanation). Plan 02-03's gate uses `passed` and
/// `details` to report violations to the user.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct RiskFilterCheck {
    /// Short name of the check (e.g. "martingale", "grid").
    pub name: String,
    /// Whether this check passed (true = no violation found).
    pub passed: bool,
    /// Human-readable detail — always populated even on pass.
    pub details: String,
}

/// Aggregate result of all structural risk checks.
///
/// `passed = true` only when ALL individual checks passed.
/// `checks` is empty in the Phase 2 stub; Plan 02-02 populates it with
/// one entry per detector (martingale / grid / asymmetric_payoff).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct RiskFilterReport {
    /// True only if ALL individual checks passed.
    pub passed: bool,
    /// The individual check results (one per detector).
    pub checks: Vec<RiskFilterCheck>,
}

impl RiskFilterReport {
    /// Convenience constructor for a passing report (no checks).
    pub fn pass() -> Self {
        Self {
            passed: true,
            checks: vec![],
        }
    }
}

/// Run the structural risk filter against a backtest report.
///
/// Plan 02-02 stub — always passes.
/// **This function MUST be replaced by Plan 02-02.**
pub fn run_structural_filter(
    _report: &phalanx_domain::backtest::SummaryMetrics,
) -> RiskFilterReport {
    RiskFilterReport::pass()
}
