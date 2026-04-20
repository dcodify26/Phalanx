//! Tail-risk penalty functions.
//!
//! The tail-risk penalty captures the risk of consecutive losing streaks,
//! which traditional Sharpe/Sortino ratios can miss because they average
//! over all returns. A strategy with a long losing streak may still have
//! a positive mean return, but the drawdown during the streak is the
//! "tail" risk that matters in practice.

use phalanx_domain::backtest::Trade;
use rust_decimal::prelude::ToPrimitive;

/// Count the maximum consecutive losing round-trips.
///
/// A "loss" is a `Trade::RoundTrip` whose `close.profit < 0`.
/// `OpenAtEnd` and `BalanceEvent` trades are ignored.
pub fn max_consecutive_losses(trades: &[Trade]) -> u32 {
    let mut max_streak = 0u32;
    let mut current_streak = 0u32;

    for trade in trades {
        if let Trade::RoundTrip { close, .. } = trade {
            if let Some(profit) = &close.profit {
                if let Some(p_f64) = profit.to_f64() {
                    if p_f64 < 0.0 {
                        current_streak += 1;
                        if current_streak > max_streak {
                            max_streak = current_streak;
                        }
                    } else {
                        current_streak = 0;
                    }
                }
            }
        }
    }

    max_streak
}

/// Tail-risk penalty score.
///
/// `max_consecutive_losses × max_drawdown_pct` — a raw interaction term
/// that grows when both the streak length AND the peak drawdown are large.
///
/// The penalty is additive-subtracted from the IS score in `compose_weighted`
/// (multiplied by `weights.tail_risk_penalty`).
pub fn penalty(trades: &[Trade], max_drawdown_pct: f64) -> f64 {
    max_consecutive_losses(trades) as f64 * max_drawdown_pct.abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use phalanx_domain::backtest::{Operation, Trade, TradeKind};
    use rust_decimal::Decimal;
    use std::str::FromStr;
    use chrono::NaiveDateTime;

    fn ts(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap()
    }

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn make_rt(profit: &str) -> Trade {
        let open = Operation {
            time: ts("2024-01-01T09:00:00"),
            kind: TradeKind::Buy,
            order: 1,
            size: dec("0.10"),
            price: dec("2000.00"),
            sl: None,
            tp: None,
            profit: None,
            balance_after: None,
        };
        let close = Operation {
            time: ts("2024-01-01T14:00:00"),
            kind: TradeKind::Close,
            order: 1,
            size: dec("0.10"),
            price: dec("2010.00"),
            sl: None,
            tp: None,
            profit: Some(dec(profit)),
            balance_after: None,
        };
        Trade::RoundTrip { open, close }
    }

    #[test]
    fn max_consecutive_losses_basic() {
        let trades = vec![
            make_rt("50.00"),  // win
            make_rt("-20.00"), // loss
            make_rt("-20.00"), // loss
            make_rt("-20.00"), // loss — streak of 3
            make_rt("50.00"),  // win
            make_rt("-10.00"), // loss — streak of 1
        ];
        assert_eq!(max_consecutive_losses(&trades), 3);
    }

    #[test]
    fn max_consecutive_losses_all_wins() {
        let trades = vec![make_rt("50.00"), make_rt("50.00")];
        assert_eq!(max_consecutive_losses(&trades), 0);
    }

    #[test]
    fn penalty_increases_with_loss_streak() {
        // Fixture A: 5 losses in a row
        let trades_a: Vec<Trade> = (0..5)
            .map(|_| make_rt("-20.00"))
            .collect();
        // Fixture B: 2 losses in a row
        let trades_b: Vec<Trade> = (0..2)
            .map(|_| make_rt("-20.00"))
            .collect();

        let pa = penalty(&trades_a, 10.0);
        let pb = penalty(&trades_b, 10.0);
        assert!(pa > pb, "penalty_A ({pa}) should be > penalty_B ({pb})");
    }
}
