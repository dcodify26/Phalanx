//! Tournament submission gate.
//!
//! TOURN-03: `enforce_tournament_gates` collects ALL rejection reasons
//! (not first-fail) so the UI can show every gate that failed at once.
//!
//! ## Gate order (matches Plan 02-03 spec)
//!
//! 1. mode-is-tournament
//! 2. IS+OOS metadata present (implicit — checked by mode check)
//! 3. symbol in locked set
//! 4. modelling quality ≥ floor
//! 5. spread > 0
//! 6. trades ≥ 200
//! 7. structural filter passed
//! 8. free params ≤ cap (or override flag set)
//! 9. sensitivity holds
//!
//! Note: The structural risk filter and 200-trade gate types live in
//! `phalanx-scoring` (Plan 02-02); this module composes those with the
//! tournament-specific gates (IS/OOS metadata, free-parameter cap,
//! sensitivity holds, locked-symbol-set match).

use serde::{Deserialize, Serialize};

use phalanx_methodology::Methodology;
use phalanx_domain::backtest::SummaryMetrics;
use phalanx_scoring::compose::SubmissionMode;
use phalanx_scoring::structural_risk::RiskFilterReport;

use crate::sensitivity::SensitivityResult;

/// Every possible reason a tournament gate can reject a submission.
///
/// All variants carry enough context for the UI to render an actionable
/// message without further lookups.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GateRejection {
    /// The submission was in Lab mode, not Tournament mode.
    ModeNotTournament,
    /// The backtest's symbol was not in the season's locked symbol set.
    SymbolNotLocked {
        symbol: String,
        locked: Vec<String>,
    },
    /// Modelling quality below the season's floor.
    ModellingQualityBelowFloor {
        actual: f64,
        floor: f64,
    },
    /// Spread label was "0" (synthetic tick data — not allowed in Tournament).
    ZeroSpread,
    /// Trade count below 200 (TOURN-03 absolute minimum).
    TooFewTrades {
        count: u32,
        threshold: u32,
    },
    /// Structural risk filter detected a martingale / grid / position-sizing
    /// pattern that would produce an artificially smooth equity curve.
    StructuralFilterFailed {
        reasons: Vec<String>,
    },
    /// Methodology has more free parameters than the cap and the override
    /// flag was not set.
    TooManyFreeParameters {
        count: u32,
        max: u32,
    },
    /// Sensitivity check result has `holds = false` — the strategy is
    /// too sensitive to parameter perturbations.
    SensitivityNotHeld {
        tolerance_pct: f64,
    },
}

/// All inputs needed for a single tournament gate evaluation.
///
/// Borrowed so the caller doesn't need to clone large structs.
/// The lifetime `'a` ties all borrows to the same caller scope.
pub struct GateInput<'a> {
    /// The methodology this submission uses.
    pub methodology: &'a Methodology,
    /// The backtest report summary metrics.
    pub summary: &'a SummaryMetrics,
    /// The submission mode — must be `Tournament { .. }` or `ModeNotTournament` fires.
    pub mode: &'a SubmissionMode,
    /// The season's locked symbol set.
    pub locked_symbols: &'a [String],
    /// Modelling quality floor percentage (e.g. 90.0 for 90%).
    pub modelling_quality_floor_pct: f64,
    /// Maximum allowed free parameters.
    pub free_parameter_cap: u32,
    /// If true, `TooManyFreeParameters` is waived.
    pub free_parameter_override: bool,
    /// Pre-computed structural risk filter report from Plan 02-02.
    pub structural_filter: &'a RiskFilterReport,
    /// Pre-computed sensitivity check result.
    pub sensitivity: &'a SensitivityResult,
}

/// Run all tournament gates against the input.
///
/// Returns `Ok(())` if every gate passes, or `Err(Vec<GateRejection>)` with
/// ALL failing gates collected (not first-fail).
///
/// ## Why collect-all?
///
/// A single backtester's run might fail multiple gates simultaneously
/// (e.g. low modelling quality AND below-200 trades AND wrong symbol).
/// Showing only the first gate that failed forces the user to fix-and-retry
/// in multiple rounds. Collect-all shows the full picture at once.
pub fn enforce_tournament_gates(input: &GateInput<'_>) -> Result<(), Vec<GateRejection>> {
    let mut rejections: Vec<GateRejection> = Vec::new();

    // Gate 1: mode must be Tournament.
    let is_tournament = matches!(input.mode, SubmissionMode::Tournament { .. });
    if !is_tournament {
        rejections.push(GateRejection::ModeNotTournament);
        // If mode is not Tournament we can't extract IS/OOS windows — but
        // we still run the remaining gates against whatever is in the summary
        // so the user sees the full picture.
    }

    // Gate 3: symbol in locked set.
    if !input.locked_symbols.iter().any(|s| s == &input.summary.symbol) {
        rejections.push(GateRejection::SymbolNotLocked {
            symbol: input.summary.symbol.clone(),
            locked: input.locked_symbols.to_vec(),
        });
    }

    // Gate 4: modelling quality ≥ floor.
    if input.summary.modelling_quality_pct < input.modelling_quality_floor_pct {
        rejections.push(GateRejection::ModellingQualityBelowFloor {
            actual: input.summary.modelling_quality_pct,
            floor: input.modelling_quality_floor_pct,
        });
    }

    // Gate 5: spread > 0.
    // The spread_label is a raw string from MT4 (e.g. "Current (20)" or "0").
    // We detect zero spread by checking if the label is exactly "0" or
    // starts with "0" as a pure number (no unit suffix).
    let spread_is_zero = is_zero_spread(&input.summary.spread_label);
    if spread_is_zero {
        rejections.push(GateRejection::ZeroSpread);
    }

    // Gate 6: trades ≥ 200.
    const MIN_TRADES: u32 = 200;
    if input.summary.total_trades < MIN_TRADES {
        rejections.push(GateRejection::TooFewTrades {
            count: input.summary.total_trades,
            threshold: MIN_TRADES,
        });
    }

    // Gate 7: structural filter passed.
    if !input.structural_filter.passed {
        // Collect human-readable failure messages from the individual checks.
        // Plan 02-02's RiskFilterReport uses `checks: Vec<RiskFilterCheck>` where
        // each check has a `passed` bool + `details` string.
        let reasons: Vec<String> = input
            .structural_filter
            .checks
            .iter()
            .filter(|c| !c.passed)
            .map(|c| c.details.clone())
            .collect();
        rejections.push(GateRejection::StructuralFilterFailed { reasons });
    }

    // Gate 8: free parameters ≤ cap (unless override).
    let param_count = input.methodology.parameters.len() as u32;
    if param_count > input.free_parameter_cap && !input.free_parameter_override {
        rejections.push(GateRejection::TooManyFreeParameters {
            count: param_count,
            max: input.free_parameter_cap,
        });
    }

    // Gate 9: sensitivity holds.
    if !input.sensitivity.holds {
        rejections.push(GateRejection::SensitivityNotHeld {
            tolerance_pct: input.sensitivity.tolerance_pct,
        });
    }

    if rejections.is_empty() {
        Ok(())
    } else {
        Err(rejections)
    }
}

/// Determine whether a spread label represents zero spread.
///
/// MT4 emits spread as:
///   - "0"                      — synthetic ticks, zero spread
///   - "Current (N)"            — current variable spread, N > 0
///   - "N" where N is an int    — fixed spread in points
///
/// We reject only the literal "0" case (no current/variable prefix).
fn is_zero_spread(label: &str) -> bool {
    let trimmed = label.trim();
    // Pure zero: exactly "0" with no suffix.
    trimmed == "0"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_spread_detection_exact_zero() {
        assert!(is_zero_spread("0"));
        assert!(!is_zero_spread("Current (20)"));
        assert!(!is_zero_spread("20"));
        assert!(!is_zero_spread("0.1"));
        assert!(!is_zero_spread("0 points"));
    }
}
