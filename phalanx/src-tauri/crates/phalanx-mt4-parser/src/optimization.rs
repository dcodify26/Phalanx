//! Optimization-report detection + parameter-set extraction (INGEST-07).
//!
//! Detection: scan the title + first ~10 cells for "optimi[sz]ation"
//! (case-insensitive). When detected, count parameter-set table rows
//! and surface the count for INGEST-07 routing.
//!
//! Per-set extraction reads each row of the parameter-set table with
//! a header-driven column lookup similar to `trades::detect_columns`.
//! Phase 1 stores parameters as a string-keyed `BTreeMap`; Phase 2/4
//! may render them richly.

use crate::error::ParserError;
use crate::locale::{parse_decimal, parse_decimal_optional};
use phalanx_domain::Locale;
use rust_decimal::Decimal;
use scraper::{ElementRef, Html, Selector};
use std::collections::BTreeMap;

/// Top-level shape of the report.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReportKind {
    Single,
    Optimization { parameter_set_count: u32 },
}

/// One row from an optimization-report's parameter-set table.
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

// ─── Detection ──────────────────────────────────────────────────────

const OPTIM_MARKERS: &[&str] = &[
    "optimization report",
    "optimisation report",
    "optimization results",
    "optimisation results",
];

fn is_optimization_marker(text: &str) -> bool {
    let lower = text.to_lowercase();
    OPTIM_MARKERS.iter().any(|m| lower.contains(m))
}

pub fn detect(dom: &Html) -> Result<ReportKind, ParserError> {
    // Title check.
    if let Ok(sel) = Selector::parse("title") {
        if let Some(t) = dom.select(&sel).next() {
            let text = t.text().collect::<String>();
            if is_optimization_marker(&text) {
                let count = count_parameter_sets(dom);
                return Ok(ReportKind::Optimization {
                    parameter_set_count: count,
                });
            }
        }
    }
    // First ~10 cells.
    let cell_sel = Selector::parse("td").expect("static selector parses");
    for (i, td) in dom.select(&cell_sel).enumerate() {
        if i > 10 {
            break;
        }
        let text = td.text().collect::<String>();
        if is_optimization_marker(&text) {
            let count = count_parameter_sets(dom);
            return Ok(ReportKind::Optimization {
                parameter_set_count: count,
            });
        }
    }
    // Also look in `<h1>`/`<b>` headings — some brokers emit it there.
    if let Ok(sel) = Selector::parse("h1, h2, b") {
        for h in dom.select(&sel) {
            let text = h.text().collect::<String>();
            if is_optimization_marker(&text) {
                let count = count_parameter_sets(dom);
                return Ok(ReportKind::Optimization {
                    parameter_set_count: count,
                });
            }
        }
    }
    Ok(ReportKind::Single)
}

/// Count rows in the first table that has at least 2 body rows AND a
/// `Profit` or `Total trades` column header. Rough heuristic — better
/// than nothing for a count surface; the precise extraction happens in
/// `extract_summary`.
fn count_parameter_sets(dom: &Html) -> u32 {
    let table_sel = match Selector::parse("table") {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let row_sel = Selector::parse("tr").expect("static selector parses");
    let cell_sel = Selector::parse("td, th").expect("static selector parses");
    for table in dom.select(&table_sel) {
        let rows: Vec<_> = table.select(&row_sel).collect();
        if rows.len() < 2 {
            continue;
        }
        let header_cells: Vec<String> = rows[0]
            .select(&cell_sel)
            .map(|e| e.text().collect::<String>().to_lowercase())
            .collect();
        let has_optim_signal = header_cells.iter().any(|c| {
            c.contains("profit")
                || c.contains("total trades")
                || c.contains("expected payoff")
                || c.contains("drawdown")
        });
        if has_optim_signal {
            // Heuristic — count body rows.
            return (rows.len() as u32).saturating_sub(1);
        }
    }
    0
}

// ─── Extraction ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum OptColumn {
    Pass,
    Profit,
    TotalTrades,
    ProfitFactor,
    ExpectedPayoff,
    DrawdownPct,
    DrawdownAbs,
    /// Catch-all parameter column (kept by name).
    Param,
}

fn classify_opt_label(raw: &str) -> Option<OptColumn> {
    let s = raw.trim().to_lowercase();
    match s.as_str() {
        "pass" | "пасс" | "#" => Some(OptColumn::Pass),
        "profit" | "прибыль" | "result" => Some(OptColumn::Profit),
        "total trades" | "trades" | "сделки" => Some(OptColumn::TotalTrades),
        "profit factor" | "пф" => Some(OptColumn::ProfitFactor),
        "expected payoff" | "payoff" => Some(OptColumn::ExpectedPayoff),
        "drawdown" | "drawdown %" | "просадка" | "просадка %" => Some(OptColumn::DrawdownPct),
        "drawdown abs" | "max dd" => Some(OptColumn::DrawdownAbs),
        _ => None,
    }
}

/// (column_index, classified_kind, raw_label).
type OptColumnLayout = Vec<(usize, OptColumn, String)>;

fn find_optimization_table<'a>(
    dom: &'a Html,
) -> Option<(ElementRef<'a>, OptColumnLayout)> {
    let table_sel = Selector::parse("table").ok()?;
    let row_sel = Selector::parse("tr").ok()?;
    let cell_sel = Selector::parse("th, td").ok()?;
    for table in dom.select(&table_sel) {
        let mut rows = table.select(&row_sel);
        let first = rows.next()?;
        let labels: Vec<String> = first
            .select(&cell_sel)
            .map(|e| e.text().collect::<String>())
            .collect();
        if labels.is_empty() {
            continue;
        }
        let lowered_first: Vec<String> = labels.iter().map(|s| s.to_lowercase()).collect();
        // Need a Profit-like column to call this an opt table.
        let has_profit = lowered_first.iter().any(|s| {
            s.contains("profit") || s.contains("прибыль") || s == "result"
        });
        if !has_profit {
            continue;
        }
        let mut layout: Vec<(usize, OptColumn, String)> = Vec::new();
        for (idx, raw) in labels.iter().enumerate() {
            let kind = classify_opt_label(raw).unwrap_or(OptColumn::Param);
            layout.push((idx, kind, raw.trim().to_string()));
        }
        return Some((table, layout));
    }
    None
}

pub fn extract_summary(
    dom: &Html,
    locale: Locale,
) -> Result<OptimizationSummary, ParserError> {
    let (table, layout) = find_optimization_table(dom).ok_or_else(|| {
        ParserError::OptimizationParse {
            reason: "no parameter-set table found (no <table> with a profit-like header)".into(),
        }
    })?;
    let row_sel = Selector::parse("tr").expect("static selector parses");
    let cell_sel = Selector::parse("td").expect("static selector parses");
    let mut sets: Vec<ParameterSet> = Vec::new();
    let mut saw_header = false;
    for tr in table.select(&row_sel) {
        if !saw_header {
            saw_header = true;
            continue;
        }
        let cells: Vec<String> = tr
            .select(&cell_sel)
            .map(|td| td.text().collect::<String>().trim().to_string())
            .collect();
        if cells.is_empty() {
            continue;
        }
        let mut params: BTreeMap<String, String> = BTreeMap::new();
        let mut profit = Decimal::ZERO;
        let mut total_trades: u32 = 0;
        let mut profit_factor: Option<Decimal> = None;
        let mut expected_payoff: Option<Decimal> = None;
        let mut drawdown_pct: f64 = 0.0;
        for (idx, kind, label) in &layout {
            let raw = cells.get(*idx).cloned().unwrap_or_default();
            match kind {
                OptColumn::Profit => profit = parse_decimal(&raw, locale)?,
                OptColumn::TotalTrades => {
                    total_trades = raw
                        .replace([' ', ',', '.'], "")
                        .parse::<u32>()
                        .unwrap_or(0);
                }
                OptColumn::ProfitFactor => profit_factor = parse_decimal_optional(&raw, locale)?,
                OptColumn::ExpectedPayoff => expected_payoff = parse_decimal_optional(&raw, locale)?,
                OptColumn::DrawdownPct => {
                    drawdown_pct = raw
                        .trim_end_matches('%')
                        .replace(',', ".")
                        .trim()
                        .parse::<f64>()
                        .unwrap_or(0.0);
                }
                OptColumn::Pass | OptColumn::DrawdownAbs => {
                    // Recorded but not required.
                    params.insert(label.clone(), raw);
                }
                OptColumn::Param => {
                    if !label.is_empty() {
                        params.insert(label.clone(), raw);
                    }
                }
            }
        }
        sets.push(ParameterSet {
            params,
            profit,
            total_trades,
            profit_factor,
            expected_payoff,
            drawdown_pct,
        });
    }
    Ok(OptimizationSummary {
        parameter_set_count: sets.len() as u32,
        parameter_sets: sets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn dom(html: &str) -> Html {
        Html::parse_document(html)
    }

    #[test]
    fn detects_single_for_plain_strategy_tester_report() {
        let html = "<html><head><title>Strategy Tester: phalanx</title></head><body><table><tr><td>Strategy Tester Report</td></tr></table></body></html>";
        assert_eq!(detect(&dom(html)).unwrap(), ReportKind::Single);
    }

    #[test]
    fn detects_optimization_from_title() {
        let html = "<html><head><title>Optimisation Report</title></head>\
            <body><table>\
                <tr><th>Pass</th><th>Profit</th><th>Total trades</th></tr>\
                <tr><td>1</td><td>100.00</td><td>10</td></tr>\
                <tr><td>2</td><td>250.00</td><td>15</td></tr>\
            </table></body></html>";
        let kind = detect(&dom(html)).unwrap();
        match kind {
            ReportKind::Optimization { parameter_set_count } => {
                assert!(parameter_set_count >= 2);
            }
            other => panic!("expected Optimization, got {other:?}"),
        }
    }

    #[test]
    fn extract_summary_reads_parameter_sets() {
        let html = "<html><head><title>Optimisation Report</title></head>\
            <body><table>\
                <tr><th>Pass</th><th>Profit</th><th>Total trades</th><th>Risk</th><th>ATRPeriod</th></tr>\
                <tr><td>1</td><td>123.45</td><td>50</td><td>1.0</td><td>14</td></tr>\
                <tr><td>2</td><td>234.56</td><td>40</td><td>2.0</td><td>21</td></tr>\
            </table></body></html>";
        let summary = extract_summary(&dom(html), Locale::Dot).unwrap();
        assert_eq!(summary.parameter_set_count, 2);
        assert_eq!(summary.parameter_sets[0].total_trades, 50);
        assert_eq!(summary.parameter_sets[0].params.get("Risk").map(String::as_str), Some("1.0"));
        assert_eq!(summary.parameter_sets[1].params.get("ATRPeriod").map(String::as_str), Some("21"));
    }

    #[test]
    fn detects_optimization_from_h1_text() {
        let html = "<html><body><h1>Optimization Results</h1><table>\
            <tr><th>Pass</th><th>Profit</th><th>Total trades</th></tr>\
            <tr><td>1</td><td>100.00</td><td>10</td></tr>\
        </table></body></html>";
        match detect(&dom(html)).unwrap() {
            ReportKind::Optimization { .. } => {}
            other => panic!("expected Optimization, got {other:?}"),
        }
    }
}
