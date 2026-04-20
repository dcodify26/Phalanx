//! Summary metrics extraction (INGEST-03).
//!
//! Walks the top header table by `<tr>` and matches the first cell's
//! lowercased text against a known label set. The label-driven lookup
//! makes the parser robust against column-order changes between
//! brokers — we never rely on positional indices for *which row* a
//! field lives in.
//!
//! Empty / `—` / `-` cells in nullable fields (profit_factor,
//! expected_payoff, sharpe_ratio) round-trip to `Option::None` via
//! `locale::parse_decimal_optional`. Per the "fail loud, never
//! silently corrupt" doctrine, structural absence is surfaced rather
//! than fudged to zero.
//!
//! Suspicious-report invariant: total_trades==0 + total_net_profit !=
//! 0 returns `Err(Suspicious{...})`. Catches the mode where an
//! optimization report was accidentally routed through the single-run
//! header parser (RESEARCH §"Pitfall 4").

use crate::error::ParserError;
use crate::locale::{parse_decimal, parse_decimal_optional};
use chrono::NaiveDateTime;
use phalanx_domain::{Locale, SummaryMetrics};
use rust_decimal::Decimal;
use scraper::{ElementRef, Html, Selector};
use std::collections::HashMap;

/// Walk the header rows and produce a row-label -> cells lookup.
fn collect_rows(dom: &Html) -> HashMap<String, Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    let row_sel = match Selector::parse("table tr") {
        Ok(s) => s,
        Err(_) => return map,
    };
    let cell_sel = Selector::parse("td").expect("static selector parses");
    for tr in dom.select(&row_sel) {
        let cells: Vec<String> = tr
            .select(&cell_sel)
            .map(|td| td.text().collect::<String>().trim().to_string())
            .collect();
        if cells.is_empty() {
            continue;
        }
        // Each row may carry MULTIPLE labelled fields — MT4 packs
        // (label, value, label, value, label, value) per row in many
        // cases. Build entries for every cell that looks like a label.
        // We index by the FIRST cell so the original "first label of
        // the row" pattern still works; Task 2D cherry-picks pairs
        // from the value-side cells too via `find_pair`.
        let key = cells[0].to_ascii_lowercase();
        if !key.is_empty() {
            map.insert(key, cells.clone());
        }
    }
    map
}

/// Look up a row by lowercased first-cell label. Returns the cells of
/// that row.
fn row<'a>(
    rows: &'a HashMap<String, Vec<String>>,
    label: &str,
) -> Option<&'a Vec<String>> {
    rows.get(&label.to_ascii_lowercase())
}

/// In a row that packs multiple labelled key/value pairs, find the
/// value cell immediately following the cell whose lowercased text
/// equals `label`.
fn find_pair_value(cells: &[String], label: &str) -> Option<String> {
    let needle = label.to_ascii_lowercase();
    for (i, c) in cells.iter().enumerate() {
        if c.trim().to_ascii_lowercase() == needle {
            return cells.get(i + 1).cloned();
        }
    }
    None
}

/// Parse a `period_label` like `1 Hour (H1) 2024.01.01 00:00 -
/// 2024.12.31 23:59` into (label, start, end). The label itself is
/// the prefix up to the first date-looking token (`YYYY.`).
fn parse_period(raw: &str) -> Result<(String, NaiveDateTime, NaiveDateTime), ParserError> {
    // Locate the first "YYYY." pattern — first ASCII digit followed by
    // 3 more digits and a literal dot.
    let bytes = raw.as_bytes();
    let mut i = 0;
    let date_start = loop {
        if i + 5 > bytes.len() {
            return Err(ParserError::HeaderParse {
                field: "period".into(),
                reason: format!("could not locate date in '{raw}'"),
            });
        }
        let win = &bytes[i..i + 5];
        if win[0].is_ascii_digit()
            && win[1].is_ascii_digit()
            && win[2].is_ascii_digit()
            && win[3].is_ascii_digit()
            && win[4] == b'.'
        {
            break i;
        }
        i += 1;
    };
    let label = raw[..date_start].trim().to_string();
    let date_section = raw[date_start..].trim();
    // date_section looks like "2024.01.01 00:00 - 2024.12.31 23:59".
    // Split on " - " (with surrounding spaces).
    let parts: Vec<&str> = date_section.splitn(2, " - ").collect();
    if parts.len() != 2 {
        return Err(ParserError::HeaderParse {
            field: "period".into(),
            reason: format!("could not split start/end on ' - ' in '{date_section}'"),
        });
    }
    let start = parse_mt4_datetime(parts[0].trim())?;
    let end = parse_mt4_datetime(parts[1].trim())?;
    Ok((label, start, end))
}

/// Parse a MT4 datetime string in either `YYYY.MM.DD HH:MM` or
/// `YYYY.MM.DD HH:MM:SS` form.
fn parse_mt4_datetime(s: &str) -> Result<NaiveDateTime, ParserError> {
    for fmt in ["%Y.%m.%d %H:%M:%S", "%Y.%m.%d %H:%M"] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(s, fmt) {
            return Ok(dt);
        }
    }
    Err(ParserError::HeaderParse {
        field: "datetime".into(),
        reason: format!("could not parse '{s}' as YYYY.MM.DD HH:MM[:SS]"),
    })
}

/// Parse a `Maximal drawdown` cell like `1247.85 (10.42%)` into
/// (abs, pct).
fn parse_drawdown_pair(s: &str, locale: Locale) -> Result<(Decimal, f64), ParserError> {
    let trimmed = s.trim();
    // Find the parenthesised pct.
    let lparen = trimmed.find('(').ok_or_else(|| ParserError::HeaderParse {
        field: "drawdown".into(),
        reason: format!("no '(' in '{s}'"),
    })?;
    let rparen = trimmed.find(')').ok_or_else(|| ParserError::HeaderParse {
        field: "drawdown".into(),
        reason: format!("no ')' in '{s}'"),
    })?;
    let abs_part = trimmed[..lparen].trim();
    let pct_part = trimmed[lparen + 1..rparen].trim().trim_end_matches('%');
    let abs = parse_decimal(abs_part, locale)?;
    let pct = pct_part
        .replace(',', ".")
        .parse::<f64>()
        .map_err(|e| ParserError::HeaderParse {
            field: "drawdown_pct".into(),
            reason: e.to_string(),
        })?;
    Ok((abs, pct))
}

/// Parse a relative-drawdown cell like `10.42% (1247.85)` into
/// (pct, abs). The order is REVERSED relative to maximal drawdown —
/// MT4 emits relative as percentage-then-abs.
fn parse_relative_drawdown(
    s: &str,
    locale: Locale,
) -> Result<(f64, Decimal), ParserError> {
    let trimmed = s.trim();
    let lparen = trimmed.find('(').ok_or_else(|| ParserError::HeaderParse {
        field: "relative_drawdown".into(),
        reason: format!("no '(' in '{s}'"),
    })?;
    let rparen = trimmed.find(')').ok_or_else(|| ParserError::HeaderParse {
        field: "relative_drawdown".into(),
        reason: format!("no ')' in '{s}'"),
    })?;
    let pct_part = trimmed[..lparen].trim().trim_end_matches('%');
    let abs_part = trimmed[lparen + 1..rparen].trim();
    let pct = pct_part
        .replace(',', ".")
        .parse::<f64>()
        .map_err(|e| ParserError::HeaderParse {
            field: "relative_drawdown_pct".into(),
            reason: e.to_string(),
        })?;
    let abs = parse_decimal(abs_part, locale)?;
    Ok((pct, abs))
}

/// Parse a `Modelling quality` cell like `99.90%`.
fn parse_pct_cell(s: &str) -> Result<f64, ParserError> {
    let trimmed = s.trim().trim_end_matches('%').trim();
    trimmed
        .replace(',', ".")
        .parse::<f64>()
        .map_err(|e| ParserError::HeaderParse {
            field: "percent".into(),
            reason: e.to_string(),
        })
}

/// Read a single Decimal cell at index 1 of the row labelled `label`.
fn read_decimal_field(
    rows: &HashMap<String, Vec<String>>,
    label: &str,
    locale: Locale,
) -> Result<Decimal, ParserError> {
    let cells = row(rows, label).ok_or_else(|| ParserError::HeaderParse {
        field: label.into(),
        reason: "row not found".into(),
    })?;
    let value = cells.get(1).ok_or_else(|| ParserError::HeaderParse {
        field: label.into(),
        reason: "value cell missing".into(),
    })?;
    parse_decimal(value, locale)
}

/// Pull the MAIN extract.
pub fn extract(dom: &Html, locale: Locale) -> Result<SummaryMetrics, ParserError> {
    let rows = collect_rows(dom);

    // Symbol — value is everything after the first cell.
    let symbol_cells = row(&rows, "symbol").ok_or_else(|| ParserError::HeaderParse {
        field: "symbol".into(),
        reason: "row not found".into(),
    })?;
    let symbol_raw = symbol_cells
        .get(1)
        .ok_or_else(|| ParserError::HeaderParse {
            field: "symbol".into(),
            reason: "value cell missing".into(),
        })?
        .clone();
    // MT4 often emits `XAUUSD (Gold vs US Dollar)` — keep just the
    // ticker for the typed `symbol` field; the descriptive parens
    // would clutter snapshot diffs.
    let symbol = symbol_raw.split_whitespace().next().unwrap_or("").to_string();

    // Period
    let period_cells = row(&rows, "period").ok_or_else(|| ParserError::HeaderParse {
        field: "period".into(),
        reason: "row not found".into(),
    })?;
    let period_raw = period_cells
        .get(1)
        .ok_or_else(|| ParserError::HeaderParse {
            field: "period".into(),
            reason: "value cell missing".into(),
        })?;
    let (period_label, period_start, period_end) = parse_period(period_raw)?;

    // Initial deposit
    let initial_deposit = read_decimal_field(&rows, "initial deposit", locale)?;
    // Spread label
    let spread_label = row(&rows, "spread")
        .and_then(|c| c.get(1).cloned())
        .unwrap_or_default();

    // Total net profit / Gross profit / Gross loss
    let total_row = row(&rows, "total net profit").ok_or_else(|| ParserError::HeaderParse {
        field: "total net profit".into(),
        reason: "row not found".into(),
    })?;
    let total_net_profit = parse_decimal(
        total_row.get(1).ok_or_else(|| ParserError::HeaderParse {
            field: "total net profit".into(),
            reason: "value cell missing".into(),
        })?,
        locale,
    )?;
    let gross_profit = find_pair_value(total_row, "Gross profit")
        .ok_or_else(|| ParserError::HeaderParse {
            field: "gross profit".into(),
            reason: "pair not found in total net profit row".into(),
        })?;
    let gross_profit = parse_decimal(&gross_profit, locale)?;
    let gross_loss = find_pair_value(total_row, "Gross loss")
        .ok_or_else(|| ParserError::HeaderParse {
            field: "gross loss".into(),
            reason: "pair not found in total net profit row".into(),
        })?;
    let gross_loss = parse_decimal(&gross_loss, locale)?;

    // Profit factor / Expected payoff
    let pf_row = row(&rows, "profit factor");
    let (profit_factor, expected_payoff) = if let Some(pf_row) = pf_row {
        let pf = parse_decimal_optional(
            pf_row.get(1).map(String::as_str).unwrap_or(""),
            locale,
        )?;
        let ep = find_pair_value(pf_row, "Expected payoff")
            .map(|s| parse_decimal_optional(&s, locale))
            .transpose()?
            .flatten();
        (pf, ep)
    } else {
        (None, None)
    };

    // Drawdown row(s) — Absolute / Maximal / Relative may be on one
    // row or split across rows depending on the broker.
    let abs_dd_row = row(&rows, "absolute drawdown");
    let absolute_drawdown = abs_dd_row
        .and_then(|c| c.get(1))
        .map(|s| parse_decimal(s, locale))
        .transpose()?
        .unwrap_or(Decimal::ZERO);

    // Maximal drawdown — try same-row pair first, then own-row.
    let (maximal_drawdown_abs, maximal_drawdown_pct) = if let Some(cells) = abs_dd_row {
        if let Some(max_dd_value) = find_pair_value(cells, "Maximal drawdown") {
            parse_drawdown_pair(&max_dd_value, locale)?
        } else if let Some(max_row) = row(&rows, "maximal drawdown") {
            let val = max_row.get(1).cloned().unwrap_or_default();
            parse_drawdown_pair(&val, locale)?
        } else {
            return Err(ParserError::HeaderParse {
                field: "maximal drawdown".into(),
                reason: "neither paired with absolute drawdown nor on its own row".into(),
            });
        }
    } else if let Some(max_row) = row(&rows, "maximal drawdown") {
        let val = max_row.get(1).cloned().unwrap_or_default();
        parse_drawdown_pair(&val, locale)?
    } else {
        return Err(ParserError::HeaderParse {
            field: "maximal drawdown".into(),
            reason: "row not found".into(),
        });
    };

    // Relative drawdown
    let (relative_drawdown_pct, relative_drawdown_abs) = if let Some(cells) = abs_dd_row {
        if let Some(val) = find_pair_value(cells, "Relative drawdown") {
            parse_relative_drawdown(&val, locale)?
        } else if let Some(rel_row) = row(&rows, "relative drawdown") {
            let val = rel_row.get(1).cloned().unwrap_or_default();
            parse_relative_drawdown(&val, locale)?
        } else {
            return Err(ParserError::HeaderParse {
                field: "relative drawdown".into(),
                reason: "neither paired with absolute drawdown nor on its own row".into(),
            });
        }
    } else if let Some(rel_row) = row(&rows, "relative drawdown") {
        let val = rel_row.get(1).cloned().unwrap_or_default();
        parse_relative_drawdown(&val, locale)?
    } else {
        return Err(ParserError::HeaderParse {
            field: "relative drawdown".into(),
            reason: "row not found".into(),
        });
    };

    // Total trades — `Total trades | NN | ...` row.
    let trades_row = row(&rows, "total trades").ok_or_else(|| ParserError::HeaderParse {
        field: "total trades".into(),
        reason: "row not found".into(),
    })?;
    let total_trades = trades_row
        .get(1)
        .ok_or_else(|| ParserError::HeaderParse {
            field: "total trades".into(),
            reason: "value cell missing".into(),
        })?
        .replace([' ', ',', '.'], "")
        .parse::<u32>()
        .map_err(|e| ParserError::HeaderParse {
            field: "total trades".into(),
            reason: e.to_string(),
        })?;

    // Modelling quality is on the `Bars in test` row (cells 4..6
    // typically read `... | Modelling quality | NN.NN%`).
    let bars_row = row(&rows, "bars in test").ok_or_else(|| ParserError::HeaderParse {
        field: "bars in test".into(),
        reason: "row not found".into(),
    })?;
    let modelling_quality_pct = find_pair_value(bars_row, "Modelling quality")
        .ok_or_else(|| ParserError::HeaderParse {
            field: "modelling quality".into(),
            reason: "label not found in bars row".into(),
        })?;
    let modelling_quality_pct = parse_pct_cell(&modelling_quality_pct)?;

    // Sharpe ratio — optional (older builds omit it). Try its own row
    // first; some brokers pair it on a misc row.
    let sharpe_ratio = if let Some(sr_row) = row(&rows, "sharpe ratio") {
        parse_decimal_optional(sr_row.get(1).map(String::as_str).unwrap_or(""), locale)?
    } else {
        // Walk every row's value-cells looking for a "Sharpe ratio"
        // label paired with a value.
        let mut found = None;
        for cells in rows.values() {
            if let Some(v) = find_pair_value(cells, "Sharpe ratio") {
                if let Ok(Some(d)) = parse_decimal_optional(&v, locale) {
                    found = Some(d);
                    break;
                }
            }
        }
        found
    };

    // Suspicious-report invariant.
    if total_trades == 0 && total_net_profit != Decimal::ZERO {
        return Err(ParserError::Suspicious {
            reason: format!(
                "total_trades=0 but total_net_profit={total_net_profit} — likely \
                 mis-routed optimization report"
            ),
        });
    }

    Ok(SummaryMetrics {
        initial_deposit,
        total_net_profit,
        gross_profit,
        gross_loss,
        profit_factor,
        expected_payoff,
        absolute_drawdown,
        maximal_drawdown_abs,
        maximal_drawdown_pct,
        relative_drawdown_pct,
        relative_drawdown_abs,
        sharpe_ratio,
        total_trades,
        modelling_quality_pct,
        symbol,
        period_label,
        period_start,
        period_end,
        spread_label,
    })
}

// Public helper so other stage modules can also walk by label.
pub(crate) fn _row_for_test<'a>(rows: &'a HashMap<String, Vec<String>>, label: &str) -> Option<&'a Vec<String>> {
    row(rows, label)
}

// Silence dead_code lint on the helper exposed only inside the crate.
#[allow(dead_code)]
fn _ensure_used(d: &Html) -> ElementRef<'_> {
    d.root_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use std::str::FromStr;

    fn dom(html: &str) -> Html {
        Html::parse_document(html)
    }

    /// Mini fixture mirroring the Phase 0 sample shape — single header
    /// table, decimal-dot, English headers, 200 trades reported.
    fn icmarkets_header_dom() -> String {
        r#"<html><head><meta charset="utf-8"></head><body><table>
          <tr><td colspan="6"><b>Strategy Tester Report</b></td></tr>
          <tr><td colspan="6">Phalanx Sample EA</td></tr>
          <tr><td colspan="6">IC Markets-Demo (Build 1380)</td></tr>
          <tr><td>Symbol</td><td colspan="5">XAUUSD (Gold vs US Dollar)</td></tr>
          <tr><td>Period</td><td colspan="5">1 Hour (H1) 2024.01.01 00:00 - 2024.12.31 23:59</td></tr>
          <tr><td>Bars in test</td><td>6234</td><td>Ticks modelled</td><td>4892145</td><td>Modelling quality</td><td>99.90%</td></tr>
          <tr><td>Initial deposit</td><td colspan="5">10000.00</td></tr>
          <tr><td>Spread</td><td colspan="5">Current (20)</td></tr>
          <tr><td>Total net profit</td><td>3142.55</td><td>Gross profit</td><td>9876.40</td><td>Gross loss</td><td>-6733.85</td></tr>
          <tr><td>Profit factor</td><td>1.47</td><td>Expected payoff</td><td>15.71</td></tr>
          <tr><td>Absolute drawdown</td><td>412.30</td><td>Maximal drawdown</td><td>1247.85 (10.42%)</td><td>Relative drawdown</td><td>10.42% (1247.85)</td></tr>
          <tr><td>Total trades</td><td>200</td><td>Short positions (won %)</td><td>97 (54.64%)</td><td>Long positions (won %)</td><td>103 (52.43%)</td></tr>
        </table></body></html>"#
        .to_string()
    }

    #[test]
    fn extracts_icmarkets_header() {
        let html = icmarkets_header_dom();
        let h = extract(&dom(&html), Locale::Dot).unwrap();
        assert_eq!(h.initial_deposit, Decimal::from_str("10000.00").unwrap());
        assert_eq!(h.total_net_profit, Decimal::from_str("3142.55").unwrap());
        assert_eq!(h.gross_profit, Decimal::from_str("9876.40").unwrap());
        assert_eq!(h.gross_loss, Decimal::from_str("-6733.85").unwrap());
        assert_eq!(h.profit_factor, Some(Decimal::from_str("1.47").unwrap()));
        assert_eq!(h.expected_payoff, Some(Decimal::from_str("15.71").unwrap()));
        assert_eq!(h.absolute_drawdown, Decimal::from_str("412.30").unwrap());
        assert_eq!(
            h.maximal_drawdown_abs,
            Decimal::from_str("1247.85").unwrap()
        );
        assert!((h.maximal_drawdown_pct - 10.42).abs() < 1e-9);
        assert!((h.relative_drawdown_pct - 10.42).abs() < 1e-9);
        assert_eq!(
            h.relative_drawdown_abs,
            Decimal::from_str("1247.85").unwrap()
        );
        assert_eq!(h.total_trades, 200);
        assert!((h.modelling_quality_pct - 99.90).abs() < 1e-9);
        assert_eq!(h.symbol, "XAUUSD");
        assert_eq!(h.spread_label, "Current (20)");
        assert_eq!(
            h.period_start,
            NaiveDateTime::parse_from_str("2024-01-01 00:00:00", "%Y-%m-%d %H:%M:%S").unwrap()
        );
        assert_eq!(
            h.period_end,
            NaiveDateTime::parse_from_str("2024-12-31 23:59:00", "%Y-%m-%d %H:%M:%S").unwrap()
        );
        assert_eq!(h.sharpe_ratio, None);
    }

    #[test]
    fn handles_em_dash_in_profit_factor() {
        let html = r#"<html><body><table>
          <tr><td>Symbol</td><td>EURUSD</td></tr>
          <tr><td>Period</td><td>H1 2024.01.01 00:00 - 2024.06.30 23:59</td></tr>
          <tr><td>Bars in test</td><td>1000</td><td>Ticks modelled</td><td>1000</td><td>Modelling quality</td><td>99.00%</td></tr>
          <tr><td>Initial deposit</td><td>10000.00</td></tr>
          <tr><td>Spread</td><td>Current</td></tr>
          <tr><td>Total net profit</td><td>0.00</td><td>Gross profit</td><td>0.00</td><td>Gross loss</td><td>0.00</td></tr>
          <tr><td>Profit factor</td><td>—</td><td>Expected payoff</td><td>—</td></tr>
          <tr><td>Absolute drawdown</td><td>0.00</td><td>Maximal drawdown</td><td>0.00 (0.00%)</td><td>Relative drawdown</td><td>0.00% (0.00)</td></tr>
          <tr><td>Total trades</td><td>0</td></tr>
        </table></body></html>"#;
        let h = extract(&dom(html), Locale::Dot).unwrap();
        assert_eq!(h.profit_factor, None);
        assert_eq!(h.expected_payoff, None);
    }

    #[test]
    fn suspicious_invariant_fires_on_zero_trades_nonzero_profit() {
        let html = r#"<html><body><table>
          <tr><td>Symbol</td><td>EURUSD</td></tr>
          <tr><td>Period</td><td>H1 2024.01.01 00:00 - 2024.06.30 23:59</td></tr>
          <tr><td>Bars in test</td><td>1000</td><td>Ticks modelled</td><td>1000</td><td>Modelling quality</td><td>99.00%</td></tr>
          <tr><td>Initial deposit</td><td>10000.00</td></tr>
          <tr><td>Spread</td><td>Current</td></tr>
          <tr><td>Total net profit</td><td>500.00</td><td>Gross profit</td><td>500.00</td><td>Gross loss</td><td>0.00</td></tr>
          <tr><td>Profit factor</td><td>—</td><td>Expected payoff</td><td>—</td></tr>
          <tr><td>Absolute drawdown</td><td>0.00</td><td>Maximal drawdown</td><td>0.00 (0.00%)</td><td>Relative drawdown</td><td>0.00% (0.00)</td></tr>
          <tr><td>Total trades</td><td>0</td></tr>
        </table></body></html>"#;
        let err = extract(&dom(html), Locale::Dot).unwrap_err();
        assert!(matches!(err, ParserError::Suspicious { .. }), "{err:?}");
    }

    #[test]
    fn parses_period_label_correctly() {
        let (label, start, end) =
            parse_period("1 Hour (H1) 2024.01.01 00:00 - 2024.12.31 23:59").unwrap();
        assert_eq!(label, "1 Hour (H1)");
        assert_eq!(
            start,
            NaiveDateTime::parse_from_str("2024-01-01 00:00:00", "%Y-%m-%d %H:%M:%S").unwrap()
        );
        assert_eq!(
            end,
            NaiveDateTime::parse_from_str("2024-12-31 23:59:00", "%Y-%m-%d %H:%M:%S").unwrap()
        );
    }

    #[test]
    fn parses_drawdown_pair() {
        let (abs, pct) = parse_drawdown_pair("1247.85 (10.42%)", Locale::Dot).unwrap();
        assert_eq!(abs, Decimal::from_str("1247.85").unwrap());
        assert!((pct - 10.42).abs() < 1e-9);
    }

    #[test]
    fn parses_relative_drawdown() {
        let (pct, abs) = parse_relative_drawdown("10.42% (1247.85)", Locale::Dot).unwrap();
        assert!((pct - 10.42).abs() < 1e-9);
        assert_eq!(abs, Decimal::from_str("1247.85").unwrap());
    }
}
