//! Broker label extraction from the report header.
//!
//! MT4 convention: in the top header table, the broker line typically
//! appears as the row immediately above the `Symbol` row (e.g. "IC
//! Markets-Demo (Build 1380)"). Different broker forks vary in
//! exactly which row carries the label, so we use a label-driven scan
//! — find the `Symbol` row first, take the most recent non-empty row
//! before it that doesn't itself look like a structured key/value
//! header (more than one cell with a recognised label).

use phalanx_domain::BrokerLabel;
use scraper::{Html, Selector};

pub fn extract(dom: &Html) -> Option<BrokerLabel> {
    let row_sel = Selector::parse("table tr").ok()?;
    let cell_sel = Selector::parse("td").ok()?;

    let mut last_candidate: Option<String> = None;
    for tr in dom.select(&row_sel) {
        let cells: Vec<String> = tr
            .select(&cell_sel)
            .map(|td| td.text().collect::<String>().trim().to_string())
            .collect();
        if cells.is_empty() {
            continue;
        }
        let first_lower = cells[0].to_ascii_lowercase();
        // If we hit the Symbol row, return the last candidate above it.
        if first_lower == "symbol" {
            return last_candidate
                .filter(|s| !s.is_empty())
                .map(|raw| BrokerLabel { raw });
        }
        // Skip rows that are obviously the report title / EA name (one
        // cell, but flagged via colspan-coalesced text containing
        // "Strategy Tester Report").
        let joined = cells.join(" ").trim().to_string();
        if joined.is_empty() {
            continue;
        }
        let lower = joined.to_ascii_lowercase();
        if lower.contains("strategy tester report") {
            continue;
        }
        // Heuristic: a single-cell row whose text contains either
        // "Demo" / "Live" / "Build " / a `-` between tokens looks
        // like a broker line. Otherwise treat it as a candidate too —
        // we prefer the most recent non-empty row before Symbol.
        last_candidate = Some(joined);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn dom(html: &str) -> Html {
        Html::parse_document(html)
    }

    #[test]
    fn extracts_broker_line_above_symbol() {
        let html = r#"
        <html><body><table>
          <tr><td colspan="6"><b>Strategy Tester Report</b></td></tr>
          <tr><td colspan="6">Phalanx Sample EA</td></tr>
          <tr><td colspan="6">IC Markets-Demo (Build 1380)</td></tr>
          <tr><td>Symbol</td><td colspan="5">XAUUSD</td></tr>
        </table></body></html>"#;
        let bl = extract(&dom(html)).expect("broker");
        assert_eq!(bl.raw, "IC Markets-Demo (Build 1380)");
    }

    #[test]
    fn returns_none_when_no_symbol_row() {
        let html = "<html><body><table><tr><td>some text</td></tr></table></body></html>";
        assert_eq!(extract(&dom(html)), None);
    }
}
