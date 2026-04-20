//! Summary metrics extraction (INGEST-03).
//! Task 1 ships a stub that errors with `HeaderParse`; Task 2 fills it
//! in against the real fixture set.

use crate::error::ParserError;
use phalanx_domain::{Locale, SummaryMetrics};
use scraper::Html;

pub fn extract(_dom: &Html, _locale: Locale) -> Result<SummaryMetrics, ParserError> {
    Err(ParserError::HeaderParse {
        field: "header".into(),
        reason: "Task 2 — header extraction not yet implemented".into(),
    })
}
