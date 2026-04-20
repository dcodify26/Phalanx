//! Top-3 selection — applies the ≥70% positive OOS window gate and
//! composite-score sort.
//!
//! TOURN-06: `select_top_3` filters candidates by OOS positivity rate
//! (default 70%) and returns the top 3 by `final_score` descending.
//!
//! ## Why the 70% gate is load-bearing
//!
//! The smoothness thesis is vulnerable to strategies that win on IS data
//! and collapse on OOS data (classic overfitting signal). Requiring 70%
//! of OOS windows to be profitable forces the strategy to generalise
//! across multiple market regimes, not just the specific IS period.
//!
//! A strategy with a high IS composite score but <70% OOS positivity is
//! excluded EVEN IF its overall composite score is highest.

use serde::{Deserialize, Serialize};

/// A scored submission candidate for top-3 selection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ScoredSubmission {
    /// The backtest run ID.
    pub backtest_run_id: String,
    /// Final composite score (IS + OOS aggregate, OOS-degradation-penalised).
    pub final_score: f64,
    /// Count of OOS windows where the strategy was net-positive.
    pub positive_oos_window_count: u32,
    /// Total OOS windows computed by the walk-forward stepper.
    pub total_oos_window_count: u32,
}

impl ScoredSubmission {
    /// OOS positivity rate ∈ [0.0, 1.0]. Returns 0.0 for zero total windows
    /// to avoid division by zero (zero-window submissions are excluded).
    pub fn oos_positivity(&self) -> f64 {
        if self.total_oos_window_count == 0 {
            0.0
        } else {
            self.positive_oos_window_count as f64 / self.total_oos_window_count as f64
        }
    }
}

/// Select the top (up to) 3 submissions for graduation to forward-testing.
///
/// Filter: only candidates with `positive / total ≥ min_oos_positivity`
/// (default 0.70 for the 70% gate) are eligible.
///
/// Sort: qualifying candidates sorted by `final_score` descending.
///
/// Returns at most 3. If fewer than 3 qualify, returns all qualifying
/// candidates (TOURN-06: fewer than 3 is a valid season outcome).
pub fn select_top_3(
    submissions: &[ScoredSubmission],
    min_oos_positivity: f64,
) -> Vec<ScoredSubmission> {
    let mut qualifying: Vec<ScoredSubmission> = submissions
        .iter()
        .filter(|s| s.oos_positivity() >= min_oos_positivity)
        .cloned()
        .collect();

    // Sort descending by final_score. f64::total_cmp is stable and
    // handles NaN deterministically (NaN sorts last).
    qualifying.sort_by(|a, b| b.final_score.total_cmp(&a.final_score));

    qualifying.truncate(3);
    qualifying
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scored(id: &str, score: f64, pos: u32, total: u32) -> ScoredSubmission {
        ScoredSubmission {
            backtest_run_id: id.into(),
            final_score: score,
            positive_oos_window_count: pos,
            total_oos_window_count: total,
        }
    }

    #[test]
    fn oos_positivity_zero_when_total_zero() {
        let s = scored("x", 0.9, 0, 0);
        assert_eq!(s.oos_positivity(), 0.0);
    }

    #[test]
    fn oos_positivity_exact_70_pct() {
        let s = scored("x", 0.9, 7, 10);
        assert!((s.oos_positivity() - 0.70).abs() < 1e-9);
    }
}
