//! Property-test invariants for the composite scoring engine.
//! Tests 16-20 per the plan's behavior spec.

mod common;
use common::{make_smooth_report, make_round_trip};
use phalanx_scoring::{
    compose::{score_report, SubmissionMode, ScoringWeights},
    breakdown::ScoreOutcome,
    structural_risk::run_structural_filter,
};
use proptest::prelude::*;

fn default_weights() -> ScoringWeights {
    ScoringWeights {
        log_r2: 0.30,
        sharpe: 0.10,
        sortino: 0.10,
        calmar: 0.10,
        ulcer: 0.10,
        monthly_consistency: 0.10,
        tail_risk_penalty: 0.10,
        oos_degradation_penalty: 0.10,
    }
}

// ── Test 16: monotonicity ─────────────────────────────────────────────
proptest! {
    #[test]
    fn monotonicity_more_profit_higher_score(
        profit_a in 100.0f64..5000.0f64,
        profit_b_delta in 100.0f64..5000.0f64,
    ) {
        // report_b has more profit than report_a (same equity shape, same drawdown)
        let report_a = {
            let mut r = make_smooth_report(250);
            // Set net profit = profit_a
            r.summary.total_net_profit =
                rust_decimal::Decimal::from_str_exact(&format!("{:.2}", profit_a)).unwrap();
            r
        };
        let report_b = {
            let mut r = make_smooth_report(250);
            r.summary.total_net_profit =
                rust_decimal::Decimal::from_str_exact(&format!("{:.2}", profit_a + profit_b_delta)).unwrap();
            r
        };

        let score_a = match score_report(&report_a, &default_weights(), SubmissionMode::Lab) {
            ScoreOutcome::Scored { breakdown } => breakdown.final_score,
            _ => return Ok(()), // skip if rejected
        };
        let score_b = match score_report(&report_b, &default_weights(), SubmissionMode::Lab) {
            ScoreOutcome::Scored { breakdown } => breakdown.final_score,
            _ => return Ok(()),
        };

        prop_assert!(
            score_b >= score_a,
            "higher profit should yield higher or equal score: a={score_a}, b={score_b}"
        );
    }
}

// ── Test 17: score is finite and non-negative ─────────────────────────
proptest! {
    #[test]
    fn score_is_finite_and_non_negative(
        n_trades in 200usize..500usize,
        step in 10.0f64..500.0f64,
    ) {
        let report = {
            let mut r = make_smooth_report(n_trades);
            // Vary the equity step to get different metric values
            r.equity_points = common::make_smooth_equity(10_000.0, step, n_trades + 1);
            r
        };

        let outcome = score_report(&report, &default_weights(), SubmissionMode::Lab);
        match outcome {
            ScoreOutcome::Scored { breakdown } => {
                prop_assert!(
                    breakdown.final_score.is_finite(),
                    "final_score must be finite: {}",
                    breakdown.final_score
                );
                prop_assert!(
                    breakdown.final_score >= 0.0,
                    "final_score must be ≥ 0: {}",
                    breakdown.final_score
                );
            }
            // Rejected paths are valid outcomes for degenerate inputs
            _ => {}
        }
    }
}

// ── Test 18: OOS degradation clamped in [0, 0.5] ────────────────────
proptest! {
    #[test]
    fn oos_degradation_clamped_in_0_to_0_5(
        raw_ratio in -1.0f64..2.0f64,
    ) {
        use chrono::NaiveDateTime;
        let ts = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap();

        let report = make_smooth_report(250);
        let mode = SubmissionMode::Tournament {
            is_window: (ts("2014-01-01T00:00:00"), ts("2020-01-01T00:00:00")),
            oos_window: (ts("2020-01-01T00:00:00"), ts("2024-01-01T00:00:00")),
            oos_drop_ratio: raw_ratio,
        };
        let outcome = score_report(&report, &default_weights(), mode);
        match outcome {
            ScoreOutcome::Scored { breakdown } => {
                // final_score = is_score × (1 - clamp(ratio, 0, 0.5))
                // so final_score ≥ is_score × 0.5
                let lower_bound = breakdown.is_score * 0.5;
                prop_assert!(
                    breakdown.final_score >= lower_bound - 1e-9,
                    "final_score ({}) should be ≥ is_score × 0.5 ({})",
                    breakdown.final_score,
                    lower_bound
                );
                prop_assert!(
                    breakdown.final_score <= breakdown.is_score + 1e-9,
                    "final_score ({}) should be ≤ is_score ({})",
                    breakdown.final_score,
                    breakdown.is_score
                );
            }
            _ => {} // rejection is also valid
        }
    }
}

// ── Test 19: structural filter idempotent ────────────────────────────
proptest! {
    #[test]
    fn structural_filter_idempotent(n_trades in 5usize..50usize) {
        let report = make_smooth_report(n_trades);
        let result1 = run_structural_filter(&report);
        let result2 = run_structural_filter(&report);
        prop_assert_eq!(
            result1.passed, result2.passed,
            "structural filter must be idempotent (passed)"
        );
        prop_assert_eq!(
            result1.checks.len(), result2.checks.len(),
            "structural filter must be idempotent (check count)"
        );
        for (c1, c2) in result1.checks.iter().zip(result2.checks.iter()) {
            prop_assert_eq!(c1.passed, c2.passed, "check {} must be idempotent", c1.name);
        }
    }
}

// ── Test 20: tournament with < 200 trades returns RejectedTradeCount ──
proptest! {
    #[test]
    fn tournament_with_lt_200_trades_returns_rejected_trade_count(
        n_trades in 0usize..199usize,
    ) {
        use chrono::NaiveDateTime;
        let ts = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap();

        let report = make_smooth_report(n_trades);
        let mode = SubmissionMode::Tournament {
            is_window: (ts("2014-01-01T00:00:00"), ts("2020-01-01T00:00:00")),
            oos_window: (ts("2020-01-01T00:00:00"), ts("2024-01-01T00:00:00")),
            oos_drop_ratio: 0.0,
        };
        let outcome = score_report(&report, &default_weights(), mode);
        match outcome {
            ScoreOutcome::RejectedTradeCount { count, threshold, formula_version } => {
                prop_assert_eq!(threshold, 200, "threshold must be 200");
                prop_assert_eq!(formula_version, 1, "formula_version must be 1");
                prop_assert_eq!(count as usize, n_trades, "count should match n_trades");
            }
            other => {
                // Only RejectedStructural is also acceptable (filter might catch martingale pattern)
                match other {
                    ScoreOutcome::RejectedStructural { .. } => {}
                    ScoreOutcome::RejectedTradeCount { .. } => {}
                    ScoreOutcome::Scored { .. } => {
                        prop_assert!(
                            false,
                            "tournament with {n_trades} trades (<200) should be rejected, not scored"
                        );
                    }
                }
            }
        }
    }
}
