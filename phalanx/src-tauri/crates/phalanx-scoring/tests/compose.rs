//! Tests for phalanx-scoring::compose — score_report entry point.
//! TDD RED phase.

#![allow(dead_code, unused_variables, unused_imports)]

mod common;
use common::make_smooth_report;
use phalanx_scoring::{
    compose::{score_report, SubmissionMode, ScoringWeights},
    breakdown::ScoreOutcome,
    version::SCORING_FORMULA_VERSION,
};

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

fn lab_mode() -> SubmissionMode {
    SubmissionMode::Lab
}

// ── Test 12 ──────────────────────────────────────────────────────────
#[test]
fn score_report_in_lab_mode_skips_oos_degradation() {
    use chrono::NaiveDateTime;
    let ts = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap();

    let report = make_smooth_report(300);
    let weights = default_weights();

    let lab_outcome = score_report(&report, &weights, SubmissionMode::Lab);
    let tourn_outcome = score_report(
        &report,
        &weights,
        SubmissionMode::Tournament {
            is_window: (ts("2014-01-01T00:00:00"), ts("2020-01-01T00:00:00")),
            oos_window: (ts("2020-01-01T00:00:00"), ts("2024-01-01T00:00:00")),
            oos_drop_ratio: 0.4,
        },
    );

    // Both should score (not rejected) — clean fixture
    let lab_score = match &lab_outcome {
        ScoreOutcome::Scored { breakdown } => breakdown.final_score,
        other => panic!("expected Scored for lab, got {:?}", other),
    };
    let tourn_score = match &tourn_outcome {
        ScoreOutcome::Scored { breakdown } => breakdown.final_score,
        other => panic!("expected Scored for tournament, got {:?}", other),
    };

    // Tournament with 40% OOS degradation should score lower than Lab (no degradation)
    assert!(
        tourn_score < lab_score,
        "tournament (OOS-degraded) should be lower than lab: {tourn_score} vs {lab_score}"
    );
    // Tournament score should be approximately is_score * 0.6
    let tourn_is = match &tourn_outcome {
        ScoreOutcome::Scored { breakdown } => breakdown.is_score,
        _ => unreachable!(),
    };
    let expected_approx = tourn_is * 0.6;
    let delta = (tourn_score - expected_approx).abs();
    assert!(
        delta < 1e-6,
        "tournament final_score should ≈ is_score × 0.6: got {tourn_score}, expected ≈ {expected_approx}"
    );
}

// ── Test 13 ──────────────────────────────────────────────────────────
#[test]
fn score_report_tournament_with_failing_filter_returns_rejected_structural() {
    use chrono::NaiveDateTime;
    use phalanx_domain::backtest::{
        BrokerLabel, EquityPoint, EquityPointKind, Locale, Mt4Build, SummaryMetrics,
    };
    use phalanx_scoring::BacktestReport;
    use common::make_round_trip;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    let ts = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap();
    let dec = |s: &str| Decimal::from_str(s).unwrap();

    // Martingale fixture: 2 losses then size doubles
    let trades = vec![
        make_round_trip(1, "-50.00", "0.10"),
        make_round_trip(2, "-50.00", "0.10"),
        make_round_trip(3, "200.00", "0.20"),
    ];
    // Pad to 200 trades to avoid the trade-count gate
    let mut all_trades = trades;
    for i in 4u32..200 {
        all_trades.push(make_round_trip(i, "50.00", "0.10"));
    }

    let report = BacktestReport {
        source_path: "test.htm".to_string(),
        source_hash: "abc".to_string(),
        encoding: "UTF-8".to_string(),
        locale: Locale::Dot,
        mt4_build: Mt4Build::Unknown,
        broker_label: BrokerLabel { raw: "test".to_string() },
        summary: SummaryMetrics {
            initial_deposit: dec("10000.00"),
            total_net_profit: dec("10000.00"),
            gross_profit: dec("10200.00"),
            gross_loss: dec("-200.00"),
            profit_factor: None,
            expected_payoff: None,
            absolute_drawdown: dec("0.00"),
            maximal_drawdown_abs: dec("200.00"),
            maximal_drawdown_pct: 2.0,
            relative_drawdown_pct: 2.0,
            relative_drawdown_abs: dec("200.00"),
            sharpe_ratio: None,
            total_trades: 200,
            modelling_quality_pct: 99.9,
            symbol: "EURUSD".to_string(),
            period_label: "H1".to_string(),
            period_start: ts("2014-01-01T00:00:00"),
            period_end: ts("2024-01-01T00:00:00"),
            spread_label: "Current".to_string(),
        },
        trades: all_trades,
        equity_points: vec![
            EquityPoint {
                time: ts("2014-01-01T00:00:00"),
                balance: dec("10000.00"),
                kind: EquityPointKind::Initial,
            },
            EquityPoint {
                time: ts("2024-01-01T00:00:00"),
                balance: dec("20000.00"),
                kind: EquityPointKind::PostTrade,
            },
        ],
    };

    let outcome = score_report(
        &report,
        &default_weights(),
        SubmissionMode::Tournament {
            is_window: (ts("2014-01-01T00:00:00"), ts("2020-01-01T00:00:00")),
            oos_window: (ts("2020-01-01T00:00:00"), ts("2024-01-01T00:00:00")),
            oos_drop_ratio: 0.0,
        },
    );

    match outcome {
        ScoreOutcome::RejectedStructural { filter, formula_version } => {
            assert!(!filter.passed, "filter should have failed");
            assert_eq!(formula_version, 1, "formula_version should be 1");
        }
        other => panic!("expected RejectedStructural, got {:?}", other),
    }
}

// ── Test 14 ──────────────────────────────────────────────────────────
#[test]
fn score_report_lab_with_failing_filter_still_scores_with_warning() {
    use common::make_round_trip;

    // Same martingale fixture but in Lab mode → scores with structural_filter.passed=false
    let mut trades = vec![
        make_round_trip(1, "-50.00", "0.10"),
        make_round_trip(2, "-50.00", "0.10"),
        make_round_trip(3, "200.00", "0.20"),
    ];
    for i in 4u32..300 {
        trades.push(make_round_trip(i, "50.00", "0.10"));
    }

    let report = common::make_smooth_report(0);
    // Build a report with martingale trades mixed in
    let mut dirty_report = common::make_smooth_report(300);
    // Insert martingale pattern at start
    dirty_report.trades.insert(0, make_round_trip(1001, "-50.00", "0.10"));
    dirty_report.trades.insert(1, make_round_trip(1002, "-50.00", "0.10"));
    dirty_report.trades.insert(2, make_round_trip(1003, "200.00", "0.20"));

    let outcome = score_report(&dirty_report, &default_weights(), SubmissionMode::Lab);
    match outcome {
        ScoreOutcome::Scored { breakdown } => {
            assert!(
                !breakdown.structural_filter.passed,
                "structural_filter should be marked as failed (warning) in Lab mode"
            );
        }
        other => panic!("expected Scored with warning, got {:?}", other),
    }
}

// ── Test 15 ──────────────────────────────────────────────────────────
#[test]
fn score_includes_formula_version_1() {
    let report = make_smooth_report(300);
    let outcome = score_report(&report, &default_weights(), SubmissionMode::Lab);
    match outcome {
        ScoreOutcome::Scored { breakdown } => {
            assert_eq!(
                breakdown.formula_version,
                SCORING_FORMULA_VERSION,
                "formula_version should be {SCORING_FORMULA_VERSION}"
            );
            assert_eq!(breakdown.formula_version, 1);
        }
        other => panic!("expected Scored, got {:?}", other),
    }
}

// ── Snapshot test ─────────────────────────────────────────────────────
#[test]
fn breakdown_snapshot_for_donchian_demo() {
    // Pin the breakdown shape at v1 using a fixed smooth fixture
    let report = make_smooth_report(250);
    let outcome = score_report(&report, &default_weights(), SubmissionMode::Lab);
    let breakdown = match outcome {
        ScoreOutcome::Scored { breakdown } => breakdown,
        other => panic!("expected Scored for snapshot test, got {:?}", other),
    };
    insta::assert_json_snapshot!(&breakdown);
}
