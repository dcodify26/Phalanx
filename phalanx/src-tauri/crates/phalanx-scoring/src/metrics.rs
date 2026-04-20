//! Six closed-form metric functions for the composite scoring engine.
//!
//! All functions are pure (no I/O, no state). They consume `&[EquityPoint]`
//! or `&[Trade]` and return `Option<f64>` — `None` when the metric cannot
//! be computed (e.g., Sharpe on a flat curve, Calmar with zero drawdown,
//! monthly_consistency with < 2 months of trades).
//!
//! ## f64 conversion rule
//!
//! Convert `Decimal` to `f64` ONCE at the function boundary (first line of
//! each function), NOT inside the accumulation loop. Accumulating Decimal
//! values in the loop and converting only the final sum avoids the f64
//! precision drift that compounds on long equity curves.

use std::collections::HashMap;

use chrono::Datelike;
use phalanx_domain::backtest::{EquityPoint, SummaryMetrics, Trade};
use rust_decimal::prelude::ToPrimitive;

// ─── 1. Log R² ──────────────────────────────────────────────────────

/// R² of the log-linear fit to the equity curve.
///
/// Computes the coefficient of determination for the regression of
/// `ln(balance)` on time index `i`. Values near 1.0 indicate a perfectly
/// smooth exponential growth; values near 0 indicate random-walk noise.
///
/// Returns `None` if fewer than 2 distinct equity points are available.
pub fn log_r2(equity: &[EquityPoint]) -> Option<f64> {
    if equity.len() < 2 {
        return None;
    }

    // Convert at boundary: (i, ln(balance)) pairs
    let pairs: Vec<(f64, f64)> = equity
        .iter()
        .enumerate()
        .filter_map(|(i, ep)| {
            let b = ep.balance.to_f64()?;
            if b <= 0.0 {
                return None;
            }
            Some((i as f64, b.ln()))
        })
        .collect();

    if pairs.len() < 2 {
        return None;
    }

    let n = pairs.len() as f64;
    let mean_x = pairs.iter().map(|(x, _)| x).sum::<f64>() / n;
    let mean_y = pairs.iter().map(|(_, y)| y).sum::<f64>() / n;

    let ss_xx: f64 = pairs.iter().map(|(x, _)| (x - mean_x).powi(2)).sum();
    let ss_yy: f64 = pairs.iter().map(|(_, y)| (y - mean_y).powi(2)).sum();
    let ss_xy: f64 = pairs.iter().map(|(x, y)| (x - mean_x) * (y - mean_y)).sum();

    if ss_xx <= 0.0 || ss_yy <= 0.0 {
        return None;
    }

    let r = ss_xy / (ss_xx.sqrt() * ss_yy.sqrt());
    Some(r * r)
}

// ─── 2. Sharpe ──────────────────────────────────────────────────────

/// Sharpe ratio of the equity curve (risk-free rate = 0).
///
/// Computes point-to-point returns from consecutive equity points, then
/// returns `mean_return / std_dev_return`.
///
/// Returns `None` if variance is zero (flat curve) or fewer than 2 points.
pub fn sharpe(equity: &[EquityPoint]) -> Option<f64> {
    if equity.len() < 2 {
        return None;
    }

    // Convert at boundary
    let balances: Vec<f64> = equity
        .iter()
        .filter_map(|ep| ep.balance.to_f64())
        .collect();
    if balances.len() < 2 {
        return None;
    }

    let returns: Vec<f64> = balances.windows(2).map(|w| w[1] / w[0] - 1.0).collect();

    let n = returns.len() as f64;
    let mean = returns.iter().sum::<f64>() / n;
    let variance = returns.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / n;
    let std_dev = variance.sqrt();

    if std_dev < 1e-12 {
        return None; // flat curve — Sharpe undefined
    }

    Some(mean / std_dev)
}

// ─── 3. Sortino ─────────────────────────────────────────────────────

/// Sortino ratio: mean return / downside standard deviation.
///
/// Uses only negative returns in the denominator. Returns `None` if
/// there are no negative returns or fewer than 2 equity points.
pub fn sortino(equity: &[EquityPoint]) -> Option<f64> {
    if equity.len() < 2 {
        return None;
    }

    let balances: Vec<f64> = equity
        .iter()
        .filter_map(|ep| ep.balance.to_f64())
        .collect();
    if balances.len() < 2 {
        return None;
    }

    let returns: Vec<f64> = balances.windows(2).map(|w| w[1] / w[0] - 1.0).collect();
    let n = returns.len() as f64;
    let mean = returns.iter().sum::<f64>() / n;

    let negative_returns: Vec<f64> = returns.iter().cloned().filter(|r| *r < 0.0).collect();
    if negative_returns.is_empty() {
        return None; // no downside — Sortino undefined
    }

    let downside_variance =
        negative_returns.iter().map(|r| r.powi(2)).sum::<f64>() / negative_returns.len() as f64;
    let downside_std = downside_variance.sqrt();

    if downside_std < 1e-12 {
        return None;
    }

    Some(mean / downside_std)
}

// ─── 4. Calmar ──────────────────────────────────────────────────────

/// Calmar ratio: annualised CAGR / |max drawdown %|.
///
/// Uses `summary.maximal_drawdown_pct` (the broker-reported value, e.g.
/// 12.5 for 12.5%) and the first/last equity point's balance + period span.
///
/// Returns `None` if drawdown is zero or the period spans zero time.
pub fn calmar(equity: &[EquityPoint], summary: &SummaryMetrics) -> Option<f64> {
    if equity.len() < 2 {
        return None;
    }
    let max_dd = summary.maximal_drawdown_pct.abs();
    if max_dd < 1e-9 {
        return None;
    }

    // Convert at boundary
    let first_balance = equity.first()?.balance.to_f64()?;
    let last_balance = equity.last()?.balance.to_f64()?;

    if first_balance <= 0.0 {
        return None;
    }

    let first_time = equity.first()?.time;
    let last_time = equity.last()?.time;
    let duration_secs = (last_time - first_time).num_seconds();
    if duration_secs <= 0 {
        return None;
    }

    let years = duration_secs as f64 / (365.25 * 24.0 * 3600.0);
    if years < 1e-6 {
        return None;
    }

    // Annualised return via CAGR
    let total_return = last_balance / first_balance;
    let ann_return = total_return.powf(1.0 / years) - 1.0;

    Some(ann_return / (max_dd / 100.0))
}

// ─── 5. Ulcer Index ─────────────────────────────────────────────────

/// Peter Martin's Ulcer Index: `sqrt(mean(drawdown_pct_squared))`.
///
/// Drawdown is measured from the running peak balance. A monotonically
/// increasing curve has UI = 0.
///
/// Returns `None` if fewer than 2 points.
pub fn ulcer_index(equity: &[EquityPoint]) -> Option<f64> {
    if equity.len() < 2 {
        return None;
    }

    // Convert at boundary
    let balances: Vec<f64> = equity
        .iter()
        .filter_map(|ep| ep.balance.to_f64())
        .collect();
    if balances.len() < 2 {
        return None;
    }

    let mut running_max = balances[0];
    let mut sum_sq_dd = 0.0_f64;
    let mut count = 0_usize;

    for &b in &balances[1..] {
        if b > running_max {
            running_max = b;
        }
        if running_max > 0.0 {
            let dd_pct = (running_max - b) / running_max * 100.0;
            sum_sq_dd += dd_pct * dd_pct;
            count += 1;
        }
    }

    if count == 0 {
        return Some(0.0);
    }

    Some((sum_sq_dd / count as f64).sqrt())
}

// ─── 6. Monthly Consistency ─────────────────────────────────────────

/// Consistency of monthly returns.
///
/// Buckets `Trade::RoundTrip` profits by `(year, month)`, then computes:
/// `1 - (stddev_of_monthly_returns / |mean_of_monthly_returns|).clamp(0, 1)`.
///
/// - All months equal profit → 1.0 (perfect consistency).
/// - One spike + zero months → 0.0 (terrible consistency).
///
/// Returns `None` if fewer than 2 months of data.
pub fn monthly_consistency(trades: &[Trade]) -> Option<f64> {
    let mut monthly: HashMap<(i32, u32), f64> = HashMap::new();

    for trade in trades {
        if let Trade::RoundTrip { close, .. } = trade {
            if let Some(profit) = &close.profit {
                if let Some(profit_f64) = profit.to_f64() {
                    let key = (close.time.year(), close.time.month());
                    *monthly.entry(key).or_insert(0.0) += profit_f64;
                }
            }
        }
    }

    if monthly.len() < 2 {
        return None;
    }

    let values: Vec<f64> = monthly.values().cloned().collect();
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let abs_mean = mean.abs();

    if abs_mean < 1e-9 {
        return Some(0.0); // zero mean — treat as zero consistency
    }

    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    let std_dev = variance.sqrt();

    let cv = (std_dev / abs_mean).clamp(0.0, 1.0);
    Some(1.0 - cv)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDateTime;
    use phalanx_domain::backtest::{EquityPoint, EquityPointKind};
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn ts(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap()
    }

    fn ep(time: &str, balance: &str) -> EquityPoint {
        EquityPoint {
            time: ts(time),
            balance: Decimal::from_str(balance).unwrap(),
            kind: EquityPointKind::PostTrade,
        }
    }

    #[test]
    fn log_r2_returns_none_on_empty() {
        assert!(log_r2(&[]).is_none());
        assert!(log_r2(&[ep("2024-01-01T00:00:00", "10000.00")]).is_none());
    }

    #[test]
    fn sharpe_returns_none_on_empty() {
        assert!(sharpe(&[]).is_none());
    }

    #[test]
    fn ulcer_zero_for_strictly_increasing() {
        let eq: Vec<EquityPoint> = (0..10)
            .map(|i| {
                ep(
                    &format!("2024-01-01T{:02}:00:00", i),
                    &format!("{}", 10000 + i * 100),
                )
            })
            .collect();
        let ui = ulcer_index(&eq).unwrap();
        assert!(ui < 1e-9, "ulcer should be ~0 for monotonic up, got {ui}");
    }
}
