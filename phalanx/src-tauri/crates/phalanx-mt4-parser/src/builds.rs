//! MT4 build version detection from "Build NNNN" patterns.
//! Task 2 fills this in. Task 1 ships a stub returning `None`.

use phalanx_domain::Mt4Build;
use scraper::Html;

/// Detect the MT4 terminal build from the report header.
///
/// Returns `Some(Mt4Build::Known { build })` when found, `None`
/// otherwise. Task 1 stub returns `None`; the orchestrator promotes
/// `None` to `Mt4Build::Unknown`.
pub fn detect(_dom: &Html) -> Option<Mt4Build> {
    None
}
