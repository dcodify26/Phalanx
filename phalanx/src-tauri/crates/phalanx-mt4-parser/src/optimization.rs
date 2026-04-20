//! Optimization-report detection + parameter-set extraction (INGEST-07).
//! Task 1 ships type definitions + a default-`Single` detector so the
//! orchestrator's `match` arm compiles; Task 2 fills in real detection
//! + extraction.

use crate::error::ParserError;
use phalanx_domain::Locale;
use rust_decimal::Decimal;
use scraper::Html;
use std::collections::BTreeMap;

/// Top-level shape of the report.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReportKind {
    Single,
    Optimization { parameter_set_count: u32 },
}

/// One row from an optimization-report's parameter-set table.
///
/// Phase 1 stores parameters as a string-keyed map for forward
/// compatibility (different methodologies expose different parameter
/// sets); Phase 2/4 may render this richly. Numeric metrics (profit /
/// total_trades / drawdown_pct) are surfaced typed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ParameterSet {
    /// BTreeMap orders by key alphabetically, which matches insta's
    /// diff layout (snapshot-stable across hash-map iteration order).
    pub params: BTreeMap<String, String>,
    /// Decimal serialises as string via the workspace `serde-str`
    /// feature flag — no per-field `with` attribute needed.
    pub profit: Decimal,
    pub total_trades: u32,
    pub profit_factor: Option<Decimal>,
    pub expected_payoff: Option<Decimal>,
    pub drawdown_pct: f64,
}

/// Optimization-report payload.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OptimizationSummary {
    pub parameter_set_count: u32,
    pub parameter_sets: Vec<ParameterSet>,
}

pub fn detect(_dom: &Html) -> Result<ReportKind, ParserError> {
    Ok(ReportKind::Single)
}

pub fn extract_summary(
    _dom: &Html,
    _locale: Locale,
) -> Result<OptimizationSummary, ParserError> {
    Err(ParserError::OptimizationParse {
        reason: "Task 2 — optimization extraction not yet implemented".into(),
    })
}
