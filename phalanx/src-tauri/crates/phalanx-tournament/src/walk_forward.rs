//! Walk-forward optimisation (WFO) window stepper.
//!
//! Computes a sequence of IS (in-sample) + OOS (out-of-sample) windows
//! by stepping a fixed train+test frame across a total period. Windows
//! are computed once at submission time and stored as JSON on the score
//! row — never recomputed at view time.
//!
//! ## Default config
//!
//! 12 months train / 3 months test / 3 months step (TOURN-05 default).
//! Matching parameter names: `train_months = 12`, `test_months = 3`,
//! `step_months = 3`.
//!
//! ## Family-level overrides
//!
//! `family_default(family)` returns the per-family WFO config override.
//! Phase 2 returns the same default for all families; Phase 4 calibrates
//! per-family tuning based on live WFO results. The helper exists now so
//! Phase 4 only needs to add `match` arms — no call-site changes.
//!
//! ## Phase 4 note (sensitivity perturbation hook)
//!
//! Generating perturbed runs (re-running MT4 backtests at perturbed
//! parameters) is Phase 4 work per RESEARCH §"Open Questions" #4.
//! This module ships the stepper that generates the windows; Phase 4
//! adds the executor that calls MT4 once per window per perturbation.

use chrono::{Months, NaiveDateTime};
use phalanx_methodology::Family;
use serde::{Deserialize, Serialize};

/// One walk-forward window: an IS training period + an OOS test period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct WfoWindow {
    pub is_start: NaiveDateTime,
    pub is_end: NaiveDateTime,
    pub oos_start: NaiveDateTime,
    pub oos_end: NaiveDateTime,
}

/// Walk-forward optimisation configuration.
///
/// All values are in calendar months (chrono::Months for daylight-saving
/// correctness — Months::new(n) adds n calendar months rather than n×30
/// days).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct WfoConfig {
    /// Training (in-sample) window length in calendar months.
    pub train_months: u32,
    /// Test (out-of-sample) window length in calendar months.
    pub test_months: u32,
    /// Step size in calendar months (how far we advance each iteration).
    pub step_months: u32,
}

impl Default for WfoConfig {
    /// TOURN-05 default: 12-month train / 3-month test / 3-month step.
    fn default() -> Self {
        WfoConfig {
            train_months: 12,
            test_months: 3,
            step_months: 3,
        }
    }
}

/// Step a train+test frame across `period`, producing one `WfoWindow` per step.
///
/// The first window's IS starts at `period.0`; each subsequent window shifts
/// IS start forward by `cfg.step_months`. A window is included only if
/// `oos_end <= period.1` (the OOS window must fit entirely within the period).
///
/// Returns an empty Vec if `period.1 - period.0 < train + test` months.
pub fn step_windows(period: (NaiveDateTime, NaiveDateTime), cfg: WfoConfig) -> Vec<WfoWindow> {
    let (period_start, period_end) = period;
    let mut windows = Vec::new();
    let mut step = 0u32;

    loop {
        let is_start = period_start + Months::new(step * cfg.step_months);
        let is_end = is_start + Months::new(cfg.train_months);
        let oos_start = is_end;
        let oos_end = oos_start + Months::new(cfg.test_months);

        // Stop once the OOS window extends beyond the period.
        if oos_end > period_end {
            break;
        }

        windows.push(WfoWindow {
            is_start,
            is_end,
            oos_start,
            oos_end,
        });

        step += 1;
    }

    windows
}

/// Return the WFO config appropriate for a given methodology family.
///
/// Phase 2 returns `WfoConfig::default()` for every family (12/3/3).
/// Phase 4 calibrates per-family tuning based on live WFO results and
/// adds match arms here without changing any call sites.
pub fn family_default(_family: Family) -> WfoConfig {
    // Phase 2.x calibration: all families use the same default.
    // Phase 4 adds per-family tuning here.
    WfoConfig::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap()
    }

    #[test]
    fn default_config_is_12_3_3() {
        let cfg = WfoConfig::default();
        assert_eq!(cfg.train_months, 12);
        assert_eq!(cfg.test_months, 3);
        assert_eq!(cfg.step_months, 3);
    }

    #[test]
    fn single_window_exact_fit() {
        // A 15-month period with 12-train + 3-test → exactly one window.
        let start = ts("2020-01-01T00:00:00");
        let end = ts("2021-04-01T00:00:00"); // 15 months
        let cfg = WfoConfig::default();
        let windows = step_windows((start, end), cfg);
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0].is_start, start);
        assert_eq!(windows[0].oos_end, end);
    }
}
