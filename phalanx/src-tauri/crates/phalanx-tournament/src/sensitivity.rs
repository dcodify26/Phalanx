//! Sensitivity check data structure + evaluation function.
//!
//! TOURN-07: sensitivity check ships the data structure and the `evaluate`
//! function in Phase 2. **Generating** the perturbed runs (re-running the
//! MT4 backtest at each perturbed parameter combination) is Phase 4 work
//! per RESEARCH §"Open Questions" #4.
//!
//! ## Phase 2 usage
//!
//! Phase 2 callers (services/tournament.rs) pass a `SensitivityResult`
//! constructed as:
//!
//! ```rust,ignore
//! SensitivityResult {
//!     baseline_score: is_score,
//!     perturbations: vec![], // not yet computed
//!     tolerance_pct: 10.0,
//!     holds: true,           // vacuously true when no perturbations
//! }
//! ```
//!
//! This is an explicit "not-yet-checked" placeholder documented in the
//! service comment. Phase 4 wires real MT4 perturbation execution into
//! the perturbations Vec and calls `evaluate()` to compute `holds`.
//!
//! ## Evaluation logic
//!
//! A sensitivity check `holds` when every perturbation's final score
//! stays within `tolerance_pct` of the baseline:
//!
//! ```text
//! |baseline - perturbed| / |baseline| × 100 ≤ tolerance_pct
//! ```
//!
//! A baseline of 0 is guarded against with a minimum denominator of 1e-9.

use serde::{Deserialize, Serialize};

/// Result of one parameter perturbation run.
///
/// Phase 4 populates this from a real MT4 Strategy Tester backtest at
/// a perturbed parameter value. Phase 2 always passes an empty Vec.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct PerturbationOutcome {
    /// Human-readable label, e.g. "+10%", "-20%".
    pub label: String,
    /// The perturbation percentage applied (signed, e.g. 10.0 or -20.0).
    pub perturbation_pct: f64,
    /// The final composite score after re-running the strategy with the
    /// perturbed parameter.
    pub final_score: f64,
}

/// Aggregate result of the sensitivity check for one submission.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct SensitivityResult {
    /// The baseline composite score (IS period, unperturbed parameters).
    pub baseline_score: f64,
    /// Per-perturbation outcomes. Empty in Phase 2 (not yet computed).
    pub perturbations: Vec<PerturbationOutcome>,
    /// Maximum allowed percentage deviation from baseline.
    pub tolerance_pct: f64,
    /// True iff all perturbations are within tolerance (or Vec is empty).
    pub holds: bool,
}

/// Evaluate a set of perturbation outcomes against a baseline score.
///
/// Returns a `SensitivityResult` where `holds = true` iff every perturbation
/// keeps its final score within `tolerance_pct` percent of `baseline`.
///
/// An empty `perturbations` Vec → `holds = true` (vacuous truth: the
/// check has not been run yet, which Phase 2 callers document explicitly).
///
/// `baseline` of 0.0 is guarded with a denominator floor of 1e-9 to
/// prevent division-by-zero panics.
pub fn evaluate(
    baseline: f64,
    perturbations: Vec<PerturbationOutcome>,
    tolerance_pct: f64,
) -> SensitivityResult {
    let denom = baseline.abs().max(1e-9);
    let holds = perturbations.iter().all(|p| {
        let deviation_pct = (baseline - p.final_score).abs() / denom * 100.0;
        deviation_pct <= tolerance_pct
    });
    SensitivityResult {
        baseline_score: baseline,
        perturbations,
        tolerance_pct,
        holds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perturb(label: &str, pct: f64, score: f64) -> PerturbationOutcome {
        PerturbationOutcome {
            label: label.into(),
            perturbation_pct: pct,
            final_score: score,
        }
    }

    /// Test 22 — all perturbations within 10% of baseline (0.86) → holds.
    #[test]
    fn sensitivity_holds_true_when_all_perturbations_within_tolerance() {
        // baseline = 0.86, tolerance = 10%
        // allowed range: 0.86 ± 10% = [0.774, 0.946]
        let result = evaluate(
            0.86,
            vec![
                perturb("+10%", 10.0, 0.85),
                perturb("-10%", -10.0, 0.83),
                perturb("+20%", 20.0, 0.80),
                perturb("-20%", -20.0, 0.84),
            ],
            10.0,
        );
        assert!(result.holds, "expected holds=true, got {:?}", result);
    }

    /// Test 23 — one perturbation outside tolerance → holds = false.
    #[test]
    fn sensitivity_holds_false_when_one_perturbation_outside_tolerance() {
        let result = evaluate(
            0.86,
            vec![
                perturb("+10%", 10.0, 0.85),
                perturb("-10%", -10.0, 0.83),
                perturb("+20%", 20.0, 0.50), // way outside 10% tolerance
                perturb("-20%", -20.0, 0.84),
            ],
            10.0,
        );
        assert!(!result.holds, "expected holds=false, got {:?}", result);
    }

    #[test]
    fn empty_perturbations_vacuously_holds() {
        let result = evaluate(0.85, vec![], 10.0);
        assert!(result.holds);
    }

    #[test]
    fn zero_baseline_does_not_panic() {
        let result = evaluate(
            0.0,
            vec![perturb("+10%", 10.0, 0.1)],
            10.0,
        );
        // Just testing no panic; holds value is irrelevant here.
        let _ = result.holds;
    }
}
