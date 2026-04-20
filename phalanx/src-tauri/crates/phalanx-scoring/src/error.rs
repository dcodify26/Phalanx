//! Scoring-crate error types.

use thiserror::Error;

/// Errors that the scoring crate can produce.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum ScoringError {
    /// No trades or equity points — cannot compute any metric.
    #[error("Empty backtest report: no trades or equity points")]
    Empty,

    /// Too few trades for the requested mode.
    #[error("Not enough trades: {count} (threshold: {threshold})")]
    NotEnoughTrades { count: u32, threshold: u32 },
}
