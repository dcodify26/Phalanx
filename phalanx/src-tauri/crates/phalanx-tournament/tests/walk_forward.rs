//! Tests for walk-forward window stepper (phalanx_tournament::walk_forward).
//! Tests 15–18 per the 02-03-PLAN.md behavior spec.

mod common;

use chrono::NaiveDateTime;
use phalanx_methodology::Family;
use phalanx_tournament::walk_forward::{family_default, step_windows, WfoConfig};

fn ts(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap()
}

/// Test 15 — 4-year period with default 12/3/3 produces 12 windows.
///
/// Calculation: 48 months total, train=12, test=3, step=3.
/// First window: IS=[0,12), OOS=[12,15).
/// Windows while oos_end ≤ 48mo:
///   step 0: IS=[0,12) OOS=[12,15)
///   step 1: IS=[3,15) OOS=[15,18)
///   ...
///   step k: oos_end = 15 + k*3 ≤ 48 → k ≤ (48-15)/3 = 11
///   count = 12 windows (k=0..11 inclusive)
#[test]
fn step_windows_default_12_3_3_for_4_year_period() {
    let start = ts("2020-01-01T00:00:00");
    let end = ts("2024-01-01T00:00:00"); // exactly 4 years
    let cfg = WfoConfig::default(); // 12/3/3
    let windows = step_windows((start, end), cfg);
    assert_eq!(
        windows.len(),
        12,
        "expected 12 windows for 4-year period with 12/3/3 config, got {}",
        windows.len()
    );
    // First window's OOS end should be 15 months after start.
    let expected_first_oos_end = start + chrono::Months::new(15);
    assert_eq!(
        windows[0].oos_end, expected_first_oos_end,
        "first window oos_end mismatch"
    );
}

/// Test 16 — property: OOS window end never overflows the period end.
#[cfg(test)]
mod proptest_windows {
    use proptest::prelude::*;
    use chrono::NaiveDateTime;
    use phalanx_tournament::walk_forward::{step_windows, WfoConfig};

    fn ts_from_months(m: i64) -> NaiveDateTime {
        NaiveDateTime::parse_from_str("2020-01-01T00:00:00", "%Y-%m-%dT%H:%M:%S").unwrap()
            + chrono::Months::new(m as u32)
    }

    proptest! {
        #![proptest_config(proptest::test_runner::Config {
            cases: 256,
            ..Default::default()
        })]
        #[test]
        fn step_windows_oos_never_overflows(
            total_months in 1u32..=120u32,
            train_months in 1u32..=60u32,
            test_months in 1u32..=12u32,
            step_months in 1u32..=12u32,
        ) {
            let start = ts_from_months(0);
            let end = ts_from_months(total_months as i64);
            let cfg = WfoConfig { train_months, test_months, step_months };
            let windows = step_windows((start, end), cfg);
            for w in &windows {
                prop_assert!(
                    w.oos_end <= end,
                    "oos_end {:?} > period end {:?}",
                    w.oos_end,
                    end
                );
                prop_assert!(w.is_start >= start);
                prop_assert!(w.is_end <= w.oos_start);
                prop_assert!(w.oos_start <= w.oos_end);
            }
        }
    }
}

/// Test 17 — period shorter than train + test → 0 windows.
#[test]
fn step_windows_zero_when_period_too_short() {
    let start = ts("2024-01-01T00:00:00");
    let end = ts("2024-06-01T00:00:00"); // ~5 months
    let cfg = WfoConfig {
        train_months: 12,
        test_months: 3,
        step_months: 3,
    };
    let windows = step_windows((start, end), cfg);
    assert!(
        windows.is_empty(),
        "expected 0 windows for too-short period, got {}",
        windows.len()
    );
}

/// Test 18 — family_default resolver returns WfoConfig (falls back to default for Donchian).
#[test]
fn family_override_for_donchian() {
    let cfg = family_default(Family::Donchian);
    let default = WfoConfig::default();
    // For now all families return the default (Phase 2.x calibration).
    assert_eq!(cfg.train_months, default.train_months);
    assert_eq!(cfg.test_months, default.test_months);
    assert_eq!(cfg.step_months, default.step_months);
}
