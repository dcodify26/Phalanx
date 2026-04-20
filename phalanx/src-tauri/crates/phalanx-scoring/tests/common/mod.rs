//! Shared helpers for phalanx-scoring integration tests.
//!
//! Provides a `BacktestReportBuilder` that synthesises `BacktestReport`
//! values for tests without verbose constructor code. All values have
//! sensible defaults that produce a valid, "smooth" backtest (one that
//! should score well), and individual builder methods allow overriding
//! specific fields.

// Not every integration test binary uses every helper — allow unused items
// in this shared module without having to annotate each individually.
#![allow(dead_code)]
#![allow(unused_imports)]

use chrono::NaiveDateTime;
use phalanx_domain::backtest::{
    BrokerLabel, EquityPoint, EquityPointKind, Locale, Mt4Build, Operation, SummaryMetrics, Trade,
    TradeKind,
};
use phalanx_scoring::BacktestReport;
use rust_decimal::Decimal;
use std::str::FromStr;

fn ts(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap()
}

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

/// Build a single round-trip trade with the given profit.
pub fn make_round_trip(order: u32, profit_str: &str, size_str: &str) -> Trade {
    let open = Operation {
        time: ts("2024-01-02T09:00:00"),
        kind: TradeKind::Buy,
        order,
        size: dec(size_str),
        price: dec("2000.00"),
        sl: Some(dec("1990.00")),
        tp: Some(dec("2020.00")),
        profit: None,
        balance_after: None,
    };
    let close = Operation {
        time: ts("2024-01-02T14:00:00"),
        kind: TradeKind::Close,
        order,
        size: dec(size_str),
        price: dec("2020.00"),
        sl: Some(dec("1990.00")),
        tp: Some(dec("2020.00")),
        profit: Some(dec(profit_str)),
        balance_after: None,
    };
    Trade::RoundTrip { open, close }
}

/// Build a round-trip with explicit open/close times so grid/ordering tests
/// can place trades in specific time windows.
pub fn make_timed_round_trip(
    order: u32,
    open_time: &str,
    close_time: &str,
    open_price: &str,
    size_str: &str,
    profit_str: &str,
    sl: Option<&str>,
) -> Trade {
    let open = Operation {
        time: NaiveDateTime::parse_from_str(open_time, "%Y-%m-%dT%H:%M:%S").unwrap(),
        kind: TradeKind::Buy,
        order,
        size: dec(size_str),
        price: dec(open_price),
        sl: sl.map(dec),
        tp: None,
        profit: None,
        balance_after: None,
    };
    let close = Operation {
        time: NaiveDateTime::parse_from_str(close_time, "%Y-%m-%dT%H:%M:%S").unwrap(),
        kind: TradeKind::Close,
        order,
        size: dec(size_str),
        price: dec("2010.00"),
        sl: sl.map(dec),
        tp: None,
        profit: Some(dec(profit_str)),
        balance_after: None,
    };
    Trade::RoundTrip { open, close }
}

/// Synthesise a smooth equity curve with `n` points, starting at
/// `start_balance` and linearly growing by `step_per_point`.
pub fn make_smooth_equity(
    start_balance: f64,
    step_per_point: f64,
    n: usize,
) -> Vec<EquityPoint> {
    (0..n)
        .map(|i| {
            let balance = start_balance + (i as f64) * step_per_point;
            let time = ts("2024-01-01T00:00:00")
                + chrono::Duration::hours(i as i64);
            EquityPoint {
                time,
                balance: Decimal::from_str(&format!("{:.2}", balance)).unwrap(),
                kind: if i == 0 {
                    EquityPointKind::Initial
                } else {
                    EquityPointKind::PostTrade
                },
            }
        })
        .collect()
}

/// Build a `BacktestReport` with smooth equity, many small-win trades,
/// and the given number of total trades. Suitable as a "passing" fixture.
pub fn make_smooth_report(total_trades: usize) -> BacktestReport {
    let n = (total_trades + 1).max(2);
    let equity = make_smooth_equity(10_000.0, 50.0, n);
    let final_balance = 10_000.0 + (n as f64 - 1.0) * 50.0;

    let trades: Vec<Trade> = (0..total_trades as u32)
        .map(|i| make_round_trip(i, "50.00", "0.10"))
        .collect();

    BacktestReport {
        source_path: "test.htm".to_string(),
        source_hash: "abc123".to_string(),
        encoding: "UTF-8".to_string(),
        locale: Locale::Dot,
        mt4_build: Mt4Build::Known { build: 1380 },
        broker_label: BrokerLabel {
            raw: "IC Markets".to_string(),
        },
        summary: SummaryMetrics {
            initial_deposit: dec("10000.00"),
            total_net_profit: Decimal::from_str(&format!(
                "{:.2}",
                final_balance - 10_000.0
            ))
            .unwrap(),
            gross_profit: Decimal::from_str(&format!("{:.2}", final_balance - 10_000.0))
                .unwrap(),
            gross_loss: dec("0.00"),
            profit_factor: None,
            expected_payoff: None,
            absolute_drawdown: dec("0.00"),
            maximal_drawdown_abs: dec("100.00"),
            maximal_drawdown_pct: 1.0,
            relative_drawdown_pct: 1.0,
            relative_drawdown_abs: dec("100.00"),
            sharpe_ratio: None,
            total_trades: total_trades as u32,
            modelling_quality_pct: 99.9,
            symbol: "XAUUSD".to_string(),
            period_label: "H1".to_string(),
            period_start: ts("2014-01-01T00:00:00"),
            period_end: ts("2024-01-01T00:00:00"),
            spread_label: "Current".to_string(),
        },
        trades,
        equity_points: equity,
    }
}

/// Rebuild a `SummaryMetrics` with a different `total_net_profit` and
/// `maximal_drawdown_pct`, leaving everything else unchanged.
#[allow(dead_code)]
pub fn with_profit_and_dd(
    base: &BacktestReport,
    net_profit: f64,
    max_dd_pct: f64,
) -> BacktestReport {
    let mut r = base.clone();
    r.summary.total_net_profit =
        Decimal::from_str(&format!("{:.2}", net_profit)).unwrap();
    r.summary.maximal_drawdown_pct = max_dd_pct;
    r
}
