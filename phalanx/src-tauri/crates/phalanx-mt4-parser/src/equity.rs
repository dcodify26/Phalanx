//! Equity curve reconstruction (INGEST-05).
//! Task 1 ships a stub that returns an empty Vec; Task 2 fills it in.

use chrono::NaiveDateTime;
use phalanx_domain::{EquityPoint, Trade};
use rust_decimal::Decimal;

pub fn reconstruct(
    _trades: &[Trade],
    _initial_deposit: Decimal,
    _period_start: NaiveDateTime,
) -> Vec<EquityPoint> {
    Vec::new()
}
