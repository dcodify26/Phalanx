//! Tests for phalanx-scoring::structural_risk — martingale/grid/asymmetric detectors.
//! TDD RED phase.

mod common;
use common::{make_round_trip, make_timed_round_trip};
use phalanx_scoring::structural_risk;

// Helper to build a minimal BacktestReport from a trade list
fn report_from_trades(
    trades: Vec<phalanx_domain::backtest::Trade>,
) -> phalanx_scoring::BacktestReport {
    use phalanx_domain::backtest::{
        BrokerLabel, EquityPoint, EquityPointKind, Locale, Mt4Build, SummaryMetrics,
    };
    use rust_decimal::Decimal;
    use std::str::FromStr;
    use chrono::NaiveDateTime;

    let ts = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap();
    let dec = |s: &str| Decimal::from_str(s).unwrap();

    let n = trades.len() as u32;
    phalanx_scoring::BacktestReport {
        source_path: "test.htm".to_string(),
        source_hash: "abc".to_string(),
        encoding: "UTF-8".to_string(),
        locale: Locale::Dot,
        mt4_build: Mt4Build::Unknown,
        broker_label: BrokerLabel { raw: "test".to_string() },
        summary: SummaryMetrics {
            initial_deposit: dec("10000.00"),
            total_net_profit: dec("1000.00"),
            gross_profit: dec("1000.00"),
            gross_loss: dec("0.00"),
            profit_factor: None,
            expected_payoff: None,
            absolute_drawdown: dec("0.00"),
            maximal_drawdown_abs: dec("200.00"),
            maximal_drawdown_pct: 2.0,
            relative_drawdown_pct: 2.0,
            relative_drawdown_abs: dec("200.00"),
            sharpe_ratio: None,
            total_trades: n,
            modelling_quality_pct: 99.9,
            symbol: "EURUSD".to_string(),
            period_label: "H1".to_string(),
            period_start: ts("2020-01-01T00:00:00"),
            period_end: ts("2024-01-01T00:00:00"),
            spread_label: "Current".to_string(),
        },
        trades,
        equity_points: vec![
            EquityPoint {
                time: ts("2020-01-01T00:00:00"),
                balance: dec("10000.00"),
                kind: EquityPointKind::Initial,
            },
            EquityPoint {
                time: ts("2024-01-01T00:00:00"),
                balance: dec("11000.00"),
                kind: EquityPointKind::PostTrade,
            },
        ],
    }
}

// ── Test 7 ───────────────────────────────────────────────────────────
#[test]
fn martingale_detector_flags_size_doubling_after_2_losses() {
    // 2 consecutive losses (size 0.10) followed by win with size 0.20 → martingale
    let trades = vec![
        make_round_trip(1, "-50.00", "0.10"),
        make_round_trip(2, "-50.00", "0.10"),
        make_round_trip(3, "100.00", "0.20"),
    ];
    let report = report_from_trades(trades);
    let check = structural_risk::martingale::check(&report);
    assert!(
        !check.passed,
        "expected martingale flag, but check passed: {}",
        check.details
    );
    assert!(
        check.details.contains("1") || check.details.contains("violation"),
        "details should mention violation count: {}",
        check.details
    );
}

// ── Test 8 ───────────────────────────────────────────────────────────
#[test]
fn martingale_detector_passes_pyramiding_after_wins() {
    // 2 consecutive wins followed by size increase → pyramiding, not martingale
    let trades = vec![
        make_round_trip(1, "50.00", "0.10"),
        make_round_trip(2, "50.00", "0.10"),
        make_round_trip(3, "100.00", "0.20"),
    ];
    let report = report_from_trades(trades);
    let check = structural_risk::martingale::check(&report);
    assert!(
        check.passed,
        "pyramiding after wins should pass, but failed: {}",
        check.details
    );
}

// ── Test 9 ───────────────────────────────────────────────────────────
#[test]
fn grid_detector_flags_5_orders_within_10pct_band_no_sl() {
    use chrono::NaiveDateTime;
    // 5 trades opened within the same 24-hour window, all within ±10% of
    // a centre price, and none have a stop-loss → grid
    let base_price = 2000.0_f64;
    let trades: Vec<_> = (0u32..5)
        .map(|i| {
            // Prices within ±5% of 2000 (well within 10% band)
            let price = base_price + (i as f64) * 10.0; // 2000, 2010, 2020, 2030, 2040
            let open_time = format!("2024-01-05T{:02}:00:00", 9 + i);
            let close_time = format!("2024-01-05T{:02}:00:00", 15 + i);
            make_timed_round_trip(
                i,
                &open_time,
                &close_time,
                &format!("{:.2}", price),
                "0.10",
                "50.00",
                None, // no SL
            )
        })
        .collect();
    let report = report_from_trades(trades);
    let check = structural_risk::grid::check(&report);
    assert!(
        !check.passed,
        "expected grid flag for 5 orders in narrow band without SL, but passed: {}",
        check.details
    );
}

// ── Test 10 ──────────────────────────────────────────────────────────
#[test]
fn asymmetric_payoff_detector_flags_high_winrate_low_avg_win() {
    use phalanx_domain::backtest::{Operation, TradeKind};
    use rust_decimal::Decimal;
    use std::str::FromStr;
    use chrono::NaiveDateTime;

    let ts = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap();
    let dec = |s: &str| Decimal::from_str(s).unwrap();

    // 80% win rate, avg_win=5, avg_loss=50 → martingale / scalper trap
    // 8 wins of 5.00 each, 2 losses of 50.00 each = 10 trades
    let mut trades = vec![];
    for i in 0u32..8 {
        let open = Operation {
            time: ts("2024-01-02T09:00:00"),
            kind: TradeKind::Buy,
            order: i,
            size: dec("0.10"),
            price: dec("2000.00"),
            sl: None,
            tp: None,
            profit: None,
            balance_after: None,
        };
        let close = Operation {
            time: ts("2024-01-02T14:00:00"),
            kind: TradeKind::Close,
            order: i,
            size: dec("0.10"),
            price: dec("2005.00"),
            sl: None,
            tp: None,
            profit: Some(dec("5.00")),
            balance_after: None,
        };
        trades.push(phalanx_domain::backtest::Trade::RoundTrip { open, close });
    }
    for i in 8u32..10 {
        let open = Operation {
            time: ts("2024-01-02T09:00:00"),
            kind: TradeKind::Buy,
            order: i,
            size: dec("0.10"),
            price: dec("2000.00"),
            sl: None,
            tp: None,
            profit: None,
            balance_after: None,
        };
        let close = Operation {
            time: ts("2024-01-02T14:00:00"),
            kind: TradeKind::Close,
            order: i,
            size: dec("0.10"),
            price: dec("1950.00"),
            sl: None,
            tp: None,
            profit: Some(dec("-50.00")),
            balance_after: None,
        };
        trades.push(phalanx_domain::backtest::Trade::RoundTrip { open, close });
    }

    let report = report_from_trades(trades);
    let check = structural_risk::asymmetric_payoff::check(&report);
    assert!(
        !check.passed,
        "expected asymmetric-payoff flag (80% winrate, avg_win=5, avg_loss=50), but passed: {}",
        check.details
    );
}

// ── Test 11 ──────────────────────────────────────────────────────────
#[test]
fn run_structural_filter_aggregates_pass_fail() {
    use phalanx_scoring::structural_risk::run_structural_filter;

    // Clean report (pyramiding + no grid + balanced payoff) → passes
    let clean_trades = vec![
        make_round_trip(1, "50.00", "0.10"),
        make_round_trip(2, "50.00", "0.10"),
        make_round_trip(3, "100.00", "0.20"), // size up after wins → pyramiding, not martingale
    ];
    let clean_report = report_from_trades(clean_trades);
    let clean_result = run_structural_filter(&clean_report);
    assert!(
        clean_result.passed,
        "clean report should pass structural filter, but failed: {:?}",
        clean_result.checks.iter().filter(|c| !c.passed).map(|c| &c.name).collect::<Vec<_>>()
    );

    // Martingale report → fails
    let dirty_trades = vec![
        make_round_trip(1, "-50.00", "0.10"),
        make_round_trip(2, "-50.00", "0.10"),
        make_round_trip(3, "100.00", "0.20"),
    ];
    let dirty_report = report_from_trades(dirty_trades);
    let dirty_result = run_structural_filter(&dirty_report);
    assert!(
        !dirty_result.passed,
        "martingale report should fail structural filter"
    );
    assert!(
        dirty_result.checks.iter().any(|c| !c.passed),
        "at least one check should have failed"
    );
}
