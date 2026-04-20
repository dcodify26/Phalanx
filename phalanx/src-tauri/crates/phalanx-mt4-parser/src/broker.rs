//! Broker label extraction (e.g. "IC Markets-Demo (Build 1380)").
//! Task 2 fills this in. Task 1 ships a stub returning `None`.

use phalanx_domain::BrokerLabel;
use scraper::Html;

/// Extract the verbatim broker line from the header table. `None` if
/// the structure is unrecognisable; the orchestrator falls back to
/// `BrokerLabel::default()`.
pub fn extract(_dom: &Html) -> Option<BrokerLabel> {
    None
}
