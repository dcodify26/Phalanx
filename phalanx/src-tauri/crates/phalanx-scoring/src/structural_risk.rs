//! Structural risk filter -- detects strategy styles that game smooth-curve
//! scoring by nature (martingale, grid) or that carry hidden tail risk
//! (asymmetric payoff / martingale scalpers).
//!
//! ## Architecture invariant
//!
//! This filter MUST run **before** any metric computation in `compose::score_report`.
//! In Tournament mode, a failing filter causes `ScoreOutcome::RejectedStructural`
//! before `compose_weighted` is ever called. In Lab mode the filter runs but
//! the report is still scored (with `structural_filter.passed = false` as a
//! warning in the breakdown).

use phalanx_domain::backtest::{BacktestReport, Trade};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};

// ─── Result types ─────────────────────────────────────────────────────

/// One named check within the structural risk filter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct RiskFilterCheck {
    /// Short name of the check (e.g. "martingale", "grid", "asymmetric_payoff").
    pub name: String,
    /// Whether this check passed (true = no violation found).
    pub passed: bool,
    /// Human-readable detail -- always populated even on pass.
    pub details: String,
}

/// Aggregate result of all structural risk checks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct RiskFilterReport {
    /// True only if ALL individual checks passed.
    pub passed: bool,
    /// The individual check results (one per detector).
    pub checks: Vec<RiskFilterCheck>,
}

impl RiskFilterReport {
    /// Convenience constructor for a passing report with no checks.
    pub fn pass() -> Self {
        Self {
            passed: true,
            checks: vec![],
        }
    }
}

// ─── Public aggregator ─────────────────────────────────────────────────

/// Run all three structural risk detectors and aggregate the results.
///
/// The overall `passed` flag is `true` only when every individual check passes.
/// Called BEFORE metric computation in `compose::score_report`.
pub fn run_structural_filter(report: &BacktestReport) -> RiskFilterReport {
    let martingale_check = martingale::check(report);
    let grid_check = grid::check(report);
    let ap_check = asymmetric_payoff::check(report);

    let all_passed = martingale_check.passed && grid_check.passed && ap_check.passed;

    RiskFilterReport {
        passed: all_passed,
        checks: vec![martingale_check, grid_check, ap_check],
    }
}

// ─── Martingale detector ──────────────────────────────────────────────

pub mod martingale {
    use super::*;

    /// Detect martingale-style position scaling after losses.
    ///
    /// A violation: in a window of 3 consecutive `Trade::RoundTrip`s,
    /// positions[N-2] and positions[N-1] are losses AND
    /// positions[N].size >= 1.5 x positions[N-1].size.
    pub fn check(report: &BacktestReport) -> RiskFilterCheck {
        let round_trips: Vec<_> = report
            .trades
            .iter()
            .filter_map(|t| {
                if let Trade::RoundTrip { open, close } = t {
                    Some((open, close))
                } else {
                    None
                }
            })
            .collect();

        if round_trips.len() < 3 {
            return RiskFilterCheck {
                name: "martingale".to_string(),
                passed: true,
                details: format!(
                    "Insufficient round-trips ({}) for martingale detection",
                    round_trips.len()
                ),
            };
        }

        let mut violations = 0u32;

        for window in round_trips.windows(3) {
            let (_, close_n2) = window[0];
            let (_, close_n1) = window[1];
            let (_, close_n) = window[2];

            let profit_n2 = close_n2
                .profit
                .as_ref()
                .and_then(|p| p.to_f64())
                .unwrap_or(0.0);
            let profit_n1 = close_n1
                .profit
                .as_ref()
                .and_then(|p| p.to_f64())
                .unwrap_or(0.0);

            // Both N-2 and N-1 are losses
            if profit_n2 < 0.0 && profit_n1 < 0.0 {
                let size_n1 = close_n1.size.to_f64().unwrap_or(0.0);
                let size_n = close_n.size.to_f64().unwrap_or(0.0);

                if size_n1 > 0.0 && size_n >= 1.5 * size_n1 {
                    violations += 1;
                }
            }
        }

        if violations > 0 {
            RiskFilterCheck {
                name: "martingale".to_string(),
                passed: false,
                details: format!(
                    "martingale-style position scaling detected: {} instance(s) of \
                     size >= 1.5x after a 2-loss streak",
                    violations
                ),
            }
        } else {
            RiskFilterCheck {
                name: "martingale".to_string(),
                passed: true,
                details: "No martingale-style position scaling detected".to_string(),
            }
        }
    }
}

// ─── Grid detector ────────────────────────────────────────────────────

pub mod grid {
    use super::*;

    /// Detect grid-trading patterns.
    ///
    /// A violation: >= 5 `Trade::RoundTrip`s whose open prices all fall within
    /// 10% of a common centre price AND all have no stop-loss AND the opens
    /// occur within a 24-hour window.
    pub fn check(report: &BacktestReport) -> RiskFilterCheck {
        let round_trips: Vec<_> = report
            .trades
            .iter()
            .filter_map(|t| {
                if let Trade::RoundTrip { open, .. } = t {
                    Some(open)
                } else {
                    None
                }
            })
            .collect();

        if round_trips.len() < 5 {
            return RiskFilterCheck {
                name: "grid".to_string(),
                passed: true,
                details: format!(
                    "Insufficient round-trips ({}) for grid detection",
                    round_trips.len()
                ),
            };
        }

        let mut sorted = round_trips.clone();
        sorted.sort_by_key(|op| op.time);

        let window_secs = 24 * 3600i64;
        let mut max_in_band = 0usize;
        let mut band_details = String::new();

        for i in 0..sorted.len() {
            let anchor_time = sorted[i].time;
            // Trades within 24h window with no SL
            let window: Vec<_> = sorted[i..]
                .iter()
                .take_while(|op| (op.time - anchor_time).num_seconds() <= window_secs)
                .filter(|op| op.sl.is_none())
                .collect();

            if window.len() < 5 {
                continue;
            }

            let prices: Vec<f64> = window
                .iter()
                .filter_map(|op| op.price.to_f64())
                .collect();

            if prices.is_empty() {
                continue;
            }

            // Try each price as centre candidate
            for &centre in &prices {
                if centre <= 0.0 {
                    continue;
                }
                let band_lo = centre * 0.90;
                let band_hi = centre * 1.10;
                let in_band = prices.iter().filter(|&&p| p >= band_lo && p <= band_hi).count();
                if in_band > max_in_band {
                    max_in_band = in_band;
                    band_details =
                        format!("{in_band} trades within 10% band around {centre:.2}, no SL");
                }
            }
        }

        if max_in_band >= 5 {
            RiskFilterCheck {
                name: "grid".to_string(),
                passed: false,
                details: format!("grid-trading pattern detected: {}", band_details),
            }
        } else {
            RiskFilterCheck {
                name: "grid".to_string(),
                passed: true,
                details: "No grid-trading pattern detected".to_string(),
            }
        }
    }
}

// ─── Asymmetric payoff detector ───────────────────────────────────────

pub mod asymmetric_payoff {
    use super::*;

    /// Detect asymmetric payoff (martingale scalper pattern).
    ///
    /// Flag if: `win_rate > 0.7 AND avg_win < 0.3 x avg_loss`.
    pub fn check(report: &BacktestReport) -> RiskFilterCheck {
        let profits: Vec<f64> = report
            .trades
            .iter()
            .filter_map(|t| {
                if let Trade::RoundTrip { close, .. } = t {
                    close.profit.as_ref().and_then(|p| p.to_f64())
                } else {
                    None
                }
            })
            .collect();

        if profits.is_empty() {
            return RiskFilterCheck {
                name: "asymmetric_payoff".to_string(),
                passed: true,
                details: "No round-trips for asymmetric payoff detection".to_string(),
            };
        }

        let total = profits.len() as f64;
        let wins: Vec<f64> = profits.iter().cloned().filter(|&p| p >= 0.0).collect();
        let losses: Vec<f64> = profits.iter().cloned().filter(|&p| p < 0.0).collect();

        if wins.is_empty() || losses.is_empty() {
            return RiskFilterCheck {
                name: "asymmetric_payoff".to_string(),
                passed: true,
                details: "All wins or all losses -- asymmetric payoff check skipped".to_string(),
            };
        }

        let win_rate = wins.len() as f64 / total;
        let avg_win = wins.iter().sum::<f64>() / wins.len() as f64;
        let avg_loss = losses.iter().map(|l| l.abs()).sum::<f64>() / losses.len() as f64;

        if win_rate > 0.7 && avg_win < 0.3 * avg_loss {
            RiskFilterCheck {
                name: "asymmetric_payoff".to_string(),
                passed: false,
                details: format!(
                    "asymmetric payoff detected: win_rate={:.1}%, avg_win={:.2}, avg_loss={:.2} \
                     (avg_win < 30% of avg_loss at high win-rate is a martingale/scalper signature)",
                    win_rate * 100.0,
                    avg_win,
                    avg_loss
                ),
            }
        } else {
            RiskFilterCheck {
                name: "asymmetric_payoff".to_string(),
                passed: true,
                details: format!(
                    "Payoff ratio acceptable: win_rate={:.1}%, avg_win={:.2}, avg_loss={:.2}",
                    win_rate * 100.0,
                    avg_win,
                    avg_loss
                ),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phalanx_domain::backtest::{
        BrokerLabel, EquityPoint, EquityPointKind, Locale, Mt4Build, Operation, SummaryMetrics,
        Trade, TradeKind,
    };
    use rust_decimal::Decimal;
    use std::str::FromStr;
    use chrono::NaiveDateTime;

    fn ts(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap()
    }
    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn minimal_report(trades: Vec<Trade>) -> BacktestReport {
        let n = trades.len() as u32;
        BacktestReport {
            source_path: "test.htm".to_string(),
            source_hash: "abc".to_string(),
            encoding: "UTF-8".to_string(),
            locale: Locale::Dot,
            mt4_build: Mt4Build::Unknown,
            broker_label: BrokerLabel {
                raw: "test".to_string(),
            },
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
            equity_points: vec![EquityPoint {
                time: ts("2020-01-01T00:00:00"),
                balance: dec("10000.00"),
                kind: EquityPointKind::Initial,
            }],
        }
    }

    fn make_rt(order: u32, profit: &str, size: &str) -> Trade {
        let open = Operation {
            time: ts("2024-01-01T09:00:00"),
            kind: TradeKind::Buy,
            order,
            size: dec(size),
            price: dec("2000.00"),
            sl: None,
            tp: None,
            profit: None,
            balance_after: None,
        };
        let close = Operation {
            time: ts("2024-01-01T14:00:00"),
            kind: TradeKind::Close,
            order,
            size: dec(size),
            price: dec("2010.00"),
            sl: None,
            tp: None,
            profit: Some(dec(profit)),
            balance_after: None,
        };
        Trade::RoundTrip { open, close }
    }

    #[test]
    fn martingale_not_triggered_on_all_wins() {
        let trades: Vec<_> = (0..10).map(|i| make_rt(i, "50.00", "0.10")).collect();
        let r = minimal_report(trades);
        let check = martingale::check(&r);
        assert!(check.passed);
    }

    #[test]
    fn run_structural_filter_returns_3_checks() {
        let trades: Vec<_> = (0..10).map(|i| make_rt(i, "50.00", "0.10")).collect();
        let r = minimal_report(trades);
        let result = run_structural_filter(&r);
        assert_eq!(result.checks.len(), 3, "should have 3 checks");
    }
}
