//! Bespoke MT4 Strategy Tester `.htm` parser.
//!
//! Phase 1 keystone — every later phase consumes the parsed
//! `ParsedReport`. Pure-domain crate (no I/O, no Tauri); the host's
//! `services::ingest` layer wraps `parse_report(bytes)` with file
//! reading, dedup-by-source-hash, and progress-event emission (Plan
//! 01-03).
//!
//! Five-stage pipeline:
//!   1. `gif_strip` — byte-level pre-pass to evict embedded GIF chart
//!      images (INGEST-08) before encoding decode (memory).
//!   2. `encoding`  — BOM → meta-charset → sniff fallback (INGEST-02).
//!   3. `locale`    — decimal-comma vs decimal-dot via numeric-cell
//!      voting, never header language (RESEARCH §"Pitfall 1").
//!   4. `header` + `trades` + `equity` — extract typed structs from
//!      the DOM (INGEST-03..05).
//!   5. `optimization` — detect single-run vs optimization-report at
//!      parse time (INGEST-07).
//!
//! Trade-count validation (INGEST-06) is a hard `Err`, never a
//! warning; mismatched counts mean the parser missed rows.

#![forbid(unsafe_code)]

mod error;

pub mod gif_strip;
// `pub mod` so integration tests + property tests can import the
// stage-level helpers (e.g. `phalanx_mt4_parser::locale::parse_decimal`).
// Consumers of the public API should still use `parse_report` only.
pub mod encoding;
pub mod locale;

// Stage modules filled in Task 2 — declared now so `parse_report`
// composes the full skeleton from day one.
pub mod broker;
pub mod builds;
pub mod equity;
pub mod header;
pub mod optimization;
pub mod trades;

use scraper::Html;

pub use error::ParserError;
pub use optimization::{OptimizationSummary, ParameterSet, ReportKind};

// Re-export the shared backtest-domain types so consumers can write
// `use phalanx_mt4_parser::{Locale, Trade, ...}` without also
// depending on `phalanx_domain` directly.
pub use phalanx_domain::{
    BrokerLabel, EquityPoint, EquityPointKind, Locale, Mt4Build, Operation, SummaryMetrics,
    Trade, TradeKind,
};

// ─── Public output types ────────────────────────────────────────────

/// A parsed MT4 Strategy Tester report in one of two top-level shapes.
///
/// The `Single` variant is ~4x the size of `Optimization` because it
/// owns the full trade list + equity-curve vectors inline. We allow
/// the variant-size lint because `Single` is the overwhelming common
/// case (~99% of ingests) and boxing would force every consumer to
/// dereference through a heap indirection on the hot path. The
/// `Optimization` variant already stays small — its `parameter_sets`
/// Vec lives inside `OptimizationSummary`.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ParsedReport {
    Single(SingleRun),
    Optimization(OptimizationRun),
}

/// A single-run backtest report.
///
/// Snapshot-stable: every field is either deterministic from the
/// `.htm` bytes (no `Utc::now()`, no random IDs) or a verbatim
/// extraction. Generated IDs (`backtest_runs.id`) are stamped at the
/// repository layer (Plan 01-02), not here.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SingleRun {
    pub encoding: String,
    pub locale: Locale,
    pub build: Mt4Build,
    pub broker: BrokerLabel,
    pub header: SummaryMetrics,
    pub trades: Vec<Trade>,
    pub equity: Vec<EquityPoint>,
}

/// An optimization-report extraction (multiple parameter sets).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OptimizationRun {
    pub encoding: String,
    pub locale: Locale,
    pub build: Mt4Build,
    pub broker: BrokerLabel,
    pub summary: OptimizationSummary,
}

// ─── Public entry point ─────────────────────────────────────────────

/// Parse an MT4 Strategy Tester `.htm` report from raw bytes.
///
/// The five-stage layered pipeline; see crate docs for details.
pub fn parse_report(bytes: &[u8]) -> Result<ParsedReport, ParserError> {
    // Stage 1: strip embedded GIFs before we balloon the decoded string.
    let stripped = gif_strip::strip(bytes);
    // Stage 2: detect encoding + decode to UTF-8 String.
    let (text, enc) = encoding::decode(&stripped)?;
    let encoding_label = enc.name().to_ascii_lowercase();
    // Stage 3: parse to DOM.
    let dom = Html::parse_document(&text);
    // Stage 4: detect locale by voting across numeric cells.
    let locale = locale::detect(&dom)?;
    // Stage 5: identify single-run vs optimization.
    let kind = optimization::detect(&dom)?;
    let build = builds::detect(&dom).unwrap_or(Mt4Build::Unknown);
    let broker = broker::extract(&dom).unwrap_or_default();

    match kind {
        ReportKind::Single => {
            let header_metrics = header::extract(&dom, locale)?;
            let trades_vec = trades::extract(&dom, locale)?;
            trades::validate_count(&header_metrics, &trades_vec)?;
            let equity_vec = equity::reconstruct(
                &trades_vec,
                header_metrics.initial_deposit,
                header_metrics.period_start,
            );
            Ok(ParsedReport::Single(SingleRun {
                encoding: encoding_label,
                locale,
                build,
                broker,
                header: header_metrics,
                trades: trades_vec,
                equity: equity_vec,
            }))
        }
        ReportKind::Optimization { .. } => {
            let summary = optimization::extract_summary(&dom, locale)?;
            Ok(ParsedReport::Optimization(OptimizationRun {
                encoding: encoding_label,
                locale,
                build,
                broker,
                summary,
            }))
        }
    }
}
