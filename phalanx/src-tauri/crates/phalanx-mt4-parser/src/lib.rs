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

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal end-to-end smoke: a 2-round-trip fixture exercises every
    /// stage in `parse_report` and asserts ParsedReport::Single is the
    /// returned variant. The full broker-fixture matrix lives in
    /// `tests/snapshot.rs` (Task 3).
    #[test]
    fn parse_report_end_to_end_minimal_fixture() {
        let html = r#"<html><head><meta charset="utf-8"></head><body>
        <table>
          <tr><td colspan="6"><b>Strategy Tester Report</b></td></tr>
          <tr><td colspan="6">Phalanx Sample EA</td></tr>
          <tr><td colspan="6">Test Broker-Demo (Build 1380)</td></tr>
          <tr><td>Symbol</td><td colspan="5">EURUSD (Euro vs US Dollar)</td></tr>
          <tr><td>Period</td><td colspan="5">1 Hour (H1) 2024.01.01 00:00 - 2024.06.30 23:59</td></tr>
          <tr><td>Bars in test</td><td>1000</td><td>Ticks modelled</td><td>1000</td><td>Modelling quality</td><td>99.00%</td></tr>
          <tr><td>Initial deposit</td><td colspan="5">10000.00</td></tr>
          <tr><td>Spread</td><td colspan="5">Current</td></tr>
          <tr><td>Total net profit</td><td>50.00</td><td>Gross profit</td><td>150.00</td><td>Gross loss</td><td>-100.00</td></tr>
          <tr><td>Profit factor</td><td>1.50</td><td>Expected payoff</td><td>25.00</td></tr>
          <tr><td>Absolute drawdown</td><td>0.00</td><td>Maximal drawdown</td><td>100.00 (1.00%)</td><td>Relative drawdown</td><td>1.00% (100.00)</td></tr>
          <tr><td>Total trades</td><td>2</td><td>Short positions (won %)</td><td>0 (0.00%)</td><td>Long positions (won %)</td><td>2 (50.00%)</td></tr>
        </table>
        <table>
          <tr><th>#</th><th>Time</th><th>Type</th><th>Order</th><th>Size</th><th>Price</th><th>S/L</th><th>T/P</th><th>Profit</th><th>Balance</th></tr>
          <tr><td>1</td><td>2024.01.02 09:00</td><td>buy</td><td>1</td><td>0.10</td><td>1.0850</td><td></td><td></td><td></td><td></td></tr>
          <tr><td>2</td><td>2024.01.02 14:00</td><td>t/p</td><td>1</td><td>0.10</td><td>1.0900</td><td></td><td></td><td>150.00</td><td>10150.00</td></tr>
          <tr><td>3</td><td>2024.01.03 09:00</td><td>buy</td><td>2</td><td>0.10</td><td>1.0900</td><td></td><td></td><td></td><td></td></tr>
          <tr><td>4</td><td>2024.01.03 15:00</td><td>s/l</td><td>2</td><td>0.10</td><td>1.0800</td><td></td><td></td><td>-100.00</td><td>10050.00</td></tr>
        </table>
        </body></html>"#;
        let parsed = parse_report(html.as_bytes()).expect("parse");
        match parsed {
            ParsedReport::Single(s) => {
                assert_eq!(s.locale, Locale::Dot);
                assert_eq!(s.header.symbol, "EURUSD");
                assert_eq!(s.header.total_trades, 2);
                assert_eq!(s.trades.len(), 2);
                assert!(matches!(s.build, Mt4Build::Known { build: 1380 }));
                assert!(s.broker.raw.contains("Test Broker-Demo"));
                // Initial + 2*PreTrade + 2*PostTrade = 5
                assert_eq!(s.equity.len(), 5);
            }
            other => panic!("expected Single, got {other:?}"),
        }
    }

    #[test]
    fn parse_report_routes_optimization_variant() {
        let html = r#"<html><head><title>Optimisation Report</title></head>
        <body>
          <table>
            <tr><th>Pass</th><th>Profit</th><th>Total trades</th><th>Risk</th><th>ATRPeriod</th></tr>
            <tr><td>1</td><td>123.45</td><td>50</td><td>1.0</td><td>14</td></tr>
            <tr><td>2</td><td>234.56</td><td>40</td><td>2.0</td><td>21</td></tr>
          </table>
        </body></html>"#;
        let parsed = parse_report(html.as_bytes()).expect("parse");
        match parsed {
            ParsedReport::Optimization(o) => {
                assert!(o.summary.parameter_set_count >= 2);
            }
            other => panic!("expected Optimization, got {other:?}"),
        }
    }

    #[test]
    fn parse_report_fires_trade_count_mismatch() {
        // header.total_trades = 10 but only 2 trade rows present.
        let html = r#"<html><body>
        <table>
          <tr><td>Symbol</td><td colspan="5">EURUSD</td></tr>
          <tr><td>Period</td><td colspan="5">H1 2024.01.01 00:00 - 2024.06.30 23:59</td></tr>
          <tr><td>Bars in test</td><td>1000</td><td>Ticks modelled</td><td>1000</td><td>Modelling quality</td><td>99.00%</td></tr>
          <tr><td>Initial deposit</td><td colspan="5">10000.00</td></tr>
          <tr><td>Spread</td><td colspan="5">Current</td></tr>
          <tr><td>Total net profit</td><td>50.00</td><td>Gross profit</td><td>150.00</td><td>Gross loss</td><td>-100.00</td></tr>
          <tr><td>Profit factor</td><td>1.50</td><td>Expected payoff</td><td>25.00</td></tr>
          <tr><td>Absolute drawdown</td><td>0.00</td><td>Maximal drawdown</td><td>100.00 (1.00%)</td><td>Relative drawdown</td><td>1.00% (100.00)</td></tr>
          <tr><td>Total trades</td><td>10</td></tr>
        </table>
        <table>
          <tr><th>#</th><th>Time</th><th>Type</th><th>Order</th><th>Size</th><th>Price</th><th>S/L</th><th>T/P</th><th>Profit</th><th>Balance</th></tr>
          <tr><td>1</td><td>2024.01.02 09:00</td><td>buy</td><td>1</td><td>0.10</td><td>1.0850</td><td></td><td></td><td></td><td></td></tr>
          <tr><td>2</td><td>2024.01.02 14:00</td><td>t/p</td><td>1</td><td>0.10</td><td>1.0900</td><td></td><td></td><td>50.00</td><td>10050.00</td></tr>
        </table>
        </body></html>"#;
        let err = parse_report(html.as_bytes()).expect_err("expected mismatch");
        assert!(matches!(err, ParserError::TradeCountMismatch { .. }), "{err:?}");
    }
}
