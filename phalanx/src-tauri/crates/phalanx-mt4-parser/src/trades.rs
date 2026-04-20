//! Trade table extraction + count validation (INGEST-04, INGEST-06).
//! Task 1 ships stubs; Task 2 fills them in against the real fixtures.

use crate::error::ParserError;
use phalanx_domain::{Locale, SummaryMetrics, Trade};
use scraper::Html;

pub fn extract(_dom: &Html, _locale: Locale) -> Result<Vec<Trade>, ParserError> {
    Err(ParserError::TradeRowParse {
        row: 0,
        reason: "Task 2 — trade extraction not yet implemented".into(),
    })
}

pub fn validate_count(_header: &SummaryMetrics, _trades: &[Trade]) -> Result<(), ParserError> {
    Ok(())
}
