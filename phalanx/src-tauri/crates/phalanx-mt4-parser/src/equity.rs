//! Equity curve reconstruction (INGEST-05).
//!
//! Walks closed trades chronologically and emits a `PreTrade` /
//! `PostTrade` pair for every realised P/L event, plus a single
//! `Initial` point at `period_start`. `BalanceEvent`s are folded into
//! the running balance and emitted as one `PostTrade` point.
//! `OpenAtEnd` trades carry no realised profit and are skipped — the
//! curve reflects only realised equity.

use chrono::NaiveDateTime;
use phalanx_domain::{EquityPoint, EquityPointKind, Trade};
use rust_decimal::Decimal;

pub fn reconstruct(
    trades: &[Trade],
    initial_deposit: Decimal,
    period_start: NaiveDateTime,
) -> Vec<EquityPoint> {
    // Collect (event_time, profit_or_event_amount) pairs; sort.
    enum Event<'a> {
        Closed(&'a NaiveDateTime, Decimal),
        Balance(&'a NaiveDateTime, Decimal),
    }
    let mut events: Vec<Event<'_>> = Vec::new();
    for t in trades {
        match t {
            Trade::RoundTrip { close, .. } => {
                let p = close.profit.unwrap_or(Decimal::ZERO);
                events.push(Event::Closed(&close.time, p));
            }
            Trade::OpenAtEnd { .. } => {}
            Trade::BalanceEvent { time, amount, .. } => {
                events.push(Event::Balance(time, *amount));
            }
        }
    }
    events.sort_by_key(|e| match e {
        Event::Closed(t, _) => *t,
        Event::Balance(t, _) => *t,
    });

    let mut out = Vec::with_capacity(events.len() * 2 + 1);
    out.push(EquityPoint {
        time: period_start,
        balance: initial_deposit,
        kind: EquityPointKind::Initial,
    });
    let mut running = initial_deposit;
    for e in events {
        match e {
            Event::Closed(time, profit) => {
                out.push(EquityPoint {
                    time: *time,
                    balance: running,
                    kind: EquityPointKind::PreTrade,
                });
                running += profit;
                out.push(EquityPoint {
                    time: *time,
                    balance: running,
                    kind: EquityPointKind::PostTrade,
                });
            }
            Event::Balance(time, amount) => {
                running += amount;
                out.push(EquityPoint {
                    time: *time,
                    balance: running,
                    kind: EquityPointKind::PostTrade,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use phalanx_domain::{Operation, TradeKind};
    use pretty_assertions::assert_eq;
    use std::str::FromStr;

    fn ts(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap()
    }

    fn op(t: &str, kind: TradeKind, profit: Option<Decimal>) -> Operation {
        Operation {
            time: ts(t),
            kind,
            order: 1,
            size: Decimal::from_str("0.10").unwrap(),
            price: Decimal::from_str("1.0").unwrap(),
            sl: None,
            tp: None,
            profit,
            balance_after: None,
        }
    }

    #[test]
    fn reconstruct_produces_initial_plus_pre_post_per_trade() {
        let trades = vec![
            Trade::RoundTrip {
                open: op("2024-01-02 09:00:00", TradeKind::Buy, None),
                close: op(
                    "2024-01-02 14:00:00",
                    TradeKind::TakeProfit,
                    Some(Decimal::from_str("150.00").unwrap()),
                ),
            },
            Trade::RoundTrip {
                open: op("2024-01-03 10:00:00", TradeKind::Sell, None),
                close: op(
                    "2024-01-03 15:00:00",
                    TradeKind::StopLoss,
                    Some(Decimal::from_str("-100.00").unwrap()),
                ),
            },
        ];
        let initial = Decimal::from_str("10000.00").unwrap();
        let points = reconstruct(&trades, initial, ts("2024-01-01 00:00:00"));
        assert_eq!(points.len(), 5); // 1 initial + 2*2
        assert_eq!(points[0].kind, EquityPointKind::Initial);
        assert_eq!(points[0].balance, initial);
        assert_eq!(points[1].kind, EquityPointKind::PreTrade);
        assert_eq!(points[1].balance, initial);
        assert_eq!(points[2].kind, EquityPointKind::PostTrade);
        assert_eq!(points[2].balance, Decimal::from_str("10150.00").unwrap());
        assert_eq!(points[3].kind, EquityPointKind::PreTrade);
        assert_eq!(points[3].balance, Decimal::from_str("10150.00").unwrap());
        assert_eq!(points[4].kind, EquityPointKind::PostTrade);
        assert_eq!(points[4].balance, Decimal::from_str("10050.00").unwrap());
    }

    #[test]
    fn open_at_end_is_skipped() {
        let trades = vec![
            Trade::RoundTrip {
                open: op("2024-01-02 09:00:00", TradeKind::Buy, None),
                close: op(
                    "2024-01-02 14:00:00",
                    TradeKind::TakeProfit,
                    Some(Decimal::from_str("100.00").unwrap()),
                ),
            },
            Trade::OpenAtEnd {
                open: op("2024-01-05 09:00:00", TradeKind::Buy, None),
            },
        ];
        let points = reconstruct(
            &trades,
            Decimal::from_str("10000.00").unwrap(),
            ts("2024-01-01 00:00:00"),
        );
        assert_eq!(points.len(), 3); // Only the closed trade contributes.
    }

    #[test]
    fn balance_event_emits_one_post_trade_point() {
        let trades = vec![Trade::BalanceEvent {
            time: ts("2024-01-15 12:00:00"),
            kind: TradeKind::Deposit,
            amount: Decimal::from_str("5000.00").unwrap(),
        }];
        let points = reconstruct(
            &trades,
            Decimal::from_str("10000.00").unwrap(),
            ts("2024-01-01 00:00:00"),
        );
        assert_eq!(points.len(), 2); // Initial + one PostTrade.
        assert_eq!(points[1].kind, EquityPointKind::PostTrade);
        assert_eq!(points[1].balance, Decimal::from_str("15000.00").unwrap());
    }
}
