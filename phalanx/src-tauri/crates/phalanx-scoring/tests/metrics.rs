//! Tests for phalanx-scoring::metrics — 6 closed-form pure functions.
//! TDD RED phase: all tests reference the public API that doesn't exist yet.

mod common;

use common::{make_round_trip, make_smooth_equity};
use phalanx_scoring::{BacktestReport, metrics};

// ── Test 1 ───────────────────────────────────────────────────────────
#[test]
fn log_r2_of_perfectly_linear_curve_equals_1() {
    // Equity [100, 101, 102, ..., 200] is linear in balance (not log-linear),
    // but ln(100..200) is nearly linear because the range is less than 1 order of
    // magnitude. R² on the log scale is very high (> 0.99) for this fixture.
    let equity = make_smooth_equity(100.0, 1.0, 101);
    let r2 = metrics::log_r2(&equity).expect("should compute R²");
    assert!(
        r2 > 0.99,
        "expected R² > 0.99 for nearly-linear equity curve, got {r2}"
    );
    // For a truly exponential curve the R² approaches 1.0 even more closely.
    // Verify that an exponential series produces higher R² than a linear series.
    use phalanx_domain::backtest::{EquityPoint, EquityPointKind};
    use rust_decimal::Decimal;
    use std::str::FromStr;
    use chrono::NaiveDateTime;
    let ts = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap();
    let exp_equity: Vec<EquityPoint> = (0..101).map(|i| {
        let balance = 100.0_f64 * (1.01_f64).powi(i);
        EquityPoint {
            time: ts("2024-01-01T00:00:00") + chrono::Duration::hours(i as i64),
            balance: Decimal::from_str(&format!("{:.6}", balance)).unwrap(),
            kind: EquityPointKind::PostTrade,
        }
    }).collect();
    let exp_r2 = metrics::log_r2(&exp_equity).expect("should compute exp R²");
    assert!(
        exp_r2 > 0.9999,
        "expected R² > 0.9999 for exponential curve, got {exp_r2}"
    );
}

// ── Test 2 ───────────────────────────────────────────────────────────
#[test]
fn sharpe_of_zero_variance_returns_none() {
    // A flat equity curve has zero variance — Sharpe is undefined
    use phalanx_domain::backtest::{EquityPoint, EquityPointKind};
    use rust_decimal::Decimal;
    use std::str::FromStr;
    use chrono::NaiveDateTime;

    let time = NaiveDateTime::parse_from_str("2024-01-01T00:00:00", "%Y-%m-%dT%H:%M:%S").unwrap();
    let flat: Vec<EquityPoint> = (0..10)
        .map(|i| EquityPoint {
            time: time + chrono::Duration::hours(i),
            balance: Decimal::from_str("10000.00").unwrap(),
            kind: EquityPointKind::PostTrade,
        })
        .collect();
    let result = metrics::sharpe(&flat);
    assert!(
        result.is_none(),
        "expected None for flat equity curve, got {result:?}"
    );
}

// ── Test 3 ───────────────────────────────────────────────────────────
#[test]
fn calmar_uses_max_drawdown_from_summary() {
    use phalanx_domain::backtest::{EquityPoint, EquityPointKind, SummaryMetrics};
    use rust_decimal::Decimal;
    use std::str::FromStr;
    use chrono::NaiveDateTime;

    let ts = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap();
    let dec = |s: &str| Decimal::from_str(s).unwrap();

    // Build an equity curve that spans 10 years (not just N hours)
    // Using monthly spacing to cover 10 years = 120 months
    let start_balance = 10_000.0_f64;
    let end_balance = 11_998.0_f64;
    let n_months = 120usize;
    let step = (end_balance - start_balance) / (n_months - 1) as f64;

    let equity: Vec<EquityPoint> = (0..n_months)
        .map(|i| {
            let balance = start_balance + i as f64 * step;
            // Approximate month as 30.44 days
            let days = (i as f64 * 30.44) as i64;
            let time = ts("2014-01-01T00:00:00") + chrono::Duration::days(days);
            EquityPoint {
                time,
                balance: Decimal::from_str(&format!("{:.2}", balance)).unwrap(),
                kind: if i == 0 { EquityPointKind::Initial } else { EquityPointKind::PostTrade },
            }
        })
        .collect();

    let summary = SummaryMetrics {
        initial_deposit: dec("10000.00"),
        total_net_profit: dec("1998.00"),
        gross_profit: dec("1998.00"),
        gross_loss: dec("0.00"),
        profit_factor: None,
        expected_payoff: None,
        absolute_drawdown: dec("0.00"),
        maximal_drawdown_abs: dec("1000.00"),
        maximal_drawdown_pct: 10.0,
        relative_drawdown_pct: 10.0,
        relative_drawdown_abs: dec("1000.00"),
        sharpe_ratio: None,
        total_trades: 200,
        modelling_quality_pct: 99.9,
        symbol: "XAUUSD".to_string(),
        period_label: "H1".to_string(),
        period_start: ts("2014-01-01T00:00:00"),
        period_end: ts("2024-01-01T00:00:00"),
        spread_label: "Current".to_string(),
    };

    let calmar = metrics::calmar(&equity, &summary).expect("should compute Calmar");
    // ann_return for 11998/10000 over 10 years ≈ CAGR = (1.1998)^(1/10) - 1 ≈ 1.84%
    // Calmar = 0.0184 / (10/100) = 0.0184 / 0.1 ≈ 0.184
    assert!(calmar > 0.0, "Calmar should be positive, got {calmar}");
    assert!(calmar < 1.0, "Calmar should be < 1 for this fixture (expected ~0.18), got {calmar}");
}

// ── Test 4 ───────────────────────────────────────────────────────────
#[test]
fn ulcer_index_of_no_drawdown_curve_equals_zero() {
    // Monotonically increasing curve → no drawdown → ulcer ≈ 0
    let equity = make_smooth_equity(10_000.0, 100.0, 100);
    let ui = metrics::ulcer_index(&equity).expect("should compute ulcer");
    assert!(
        ui < 1e-9,
        "expected ulcer ≈ 0 for monotonic curve, got {ui}"
    );
}

// ── Test 5 ───────────────────────────────────────────────────────────
#[test]
fn monthly_consistency_higher_for_stable_months() {
    // 12 months of equal profit → high consistency
    // vs 1 spike month + 11 zero months → low consistency
    use phalanx_domain::backtest::{Operation, EquityPointKind, TradeKind};
    use phalanx_domain::backtest::EquityPoint;
    use rust_decimal::Decimal;
    use std::str::FromStr;
    use chrono::NaiveDateTime;

    let ts = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap();
    let dec = |s: &str| Decimal::from_str(s).unwrap();

    // Stable: one trade per month for 12 months, each with profit=100
    let stable_trades: Vec<_> = (0u32..12)
        .map(|i| {
            let month = (i + 1).max(1).min(12);
            let open_time = format!("2024-{:02}-05T09:00:00", month);
            let close_time = format!("2024-{:02}-05T14:00:00", month);
            let open = Operation {
                time: NaiveDateTime::parse_from_str(&open_time, "%Y-%m-%dT%H:%M:%S").unwrap(),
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
                time: NaiveDateTime::parse_from_str(&close_time, "%Y-%m-%dT%H:%M:%S").unwrap(),
                kind: TradeKind::Close,
                order: i,
                size: dec("0.10"),
                price: dec("2010.00"),
                sl: None,
                tp: None,
                profit: Some(dec("100.00")),
                balance_after: None,
            };
            phalanx_domain::backtest::Trade::RoundTrip { open, close }
        })
        .collect();

    // Spiky: one big trade in month 1, nothing in months 2-12
    let spiky_trades: Vec<_> = {
        let open = Operation {
            time: ts("2024-01-05T09:00:00"),
            kind: TradeKind::Buy,
            order: 0,
            size: dec("0.10"),
            price: dec("2000.00"),
            sl: None,
            tp: None,
            profit: None,
            balance_after: None,
        };
        let close = Operation {
            time: ts("2024-01-05T14:00:00"),
            kind: TradeKind::Close,
            order: 0,
            size: dec("0.10"),
            price: dec("2010.00"),
            sl: None,
            tp: None,
            profit: Some(dec("1200.00")),
            balance_after: None,
        };
        // Fill 11 more months with zero-profit trades
        let mut v = vec![phalanx_domain::backtest::Trade::RoundTrip { open, close }];
        for i in 1u32..12 {
            let month = i + 1;
            let open_time = format!("2024-{:02}-05T09:00:00", month);
            let close_time = format!("2024-{:02}-05T14:00:00", month);
            let o = Operation {
                time: NaiveDateTime::parse_from_str(&open_time, "%Y-%m-%dT%H:%M:%S").unwrap(),
                kind: TradeKind::Buy,
                order: i,
                size: dec("0.10"),
                price: dec("2000.00"),
                sl: None,
                tp: None,
                profit: None,
                balance_after: None,
            };
            let c = Operation {
                time: NaiveDateTime::parse_from_str(&close_time, "%Y-%m-%dT%H:%M:%S").unwrap(),
                kind: TradeKind::Close,
                order: i,
                size: dec("0.10"),
                price: dec("2000.00"),
                sl: None,
                tp: None,
                profit: Some(dec("0.00")),
                balance_after: None,
            };
            v.push(phalanx_domain::backtest::Trade::RoundTrip { open: o, close: c });
        }
        v
    };

    let stable_score = metrics::monthly_consistency(&stable_trades).expect("stable should compute");
    let spiky_score = metrics::monthly_consistency(&spiky_trades);
    // Spiky may return None (0 in denominator) or a lower value
    let spiky_val = spiky_score.unwrap_or(0.0);

    assert!(
        stable_score > spiky_val,
        "stable ({stable_score}) should beat spiky ({spiky_val})"
    );
}
