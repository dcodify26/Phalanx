//! Decimal-comma vs decimal-dot detection + locale-aware parsing.
//!
//! Per RESEARCH §"Pitfall 1": locale != UI language. MT4 reads the
//! broker's regional setting, not the report-renderer's UI language.
//! Some EU brokers ship decimal-comma numbers under English column
//! headers. Detect from the *numeric cells*, never from the headers.

use crate::error::ParserError;
use phalanx_domain::Locale;
use rust_decimal::Decimal;
use scraper::Html;
use std::str::FromStr;

/// Re-export so callers can match on the canonical `Locale` enum.
pub use phalanx_domain::Locale as LocaleRe;

/// Parse a string to `Decimal` using the given locale's separator
/// convention.
///
/// `Locale::Dot`:   `1,234.56` -> 1234.56  (comma is thousand sep, dot is decimal)
/// `Locale::Comma`: `1.234,56` -> 1234.56  (dot is thousand sep, comma is decimal)
///
/// Whitespace is trimmed; spaces inside numbers (some EU brokers use
/// `1 234,56`) are stripped so they're treated as thousand-separators.
pub fn parse_decimal(s: &str, locale: Locale) -> Result<Decimal, ParserError> {
    // Strip ASCII whitespace + non-breaking space inside numbers.
    let cleaned: String = s
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{00A0}')
        .collect();
    let normalized = match locale {
        Locale::Dot => cleaned.replace(',', ""),
        Locale::Comma => cleaned.replace('.', "").replace(',', "."),
    };
    Decimal::from_str(&normalized).map_err(|e| ParserError::DecimalParse {
        value: s.to_string(),
        locale,
        message: e.to_string(),
    })
}

/// Like `parse_decimal`, but treats empty / whitespace / `—` / `-` /
/// `n/a` cells as `Ok(None)`.
///
/// MT4 emits these for fields that are not computable in the current
/// run (commonly `profit_factor` when gross_loss is zero, or
/// `sharpe_ratio` on builds that don't ship it). We surface absence as
/// `None` rather than fudging to zero (which would silently bias
/// downstream scoring).
pub fn parse_decimal_optional(s: &str, locale: Locale) -> Result<Option<Decimal>, ParserError> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    match trimmed {
        "—" | "-" | "–" => return Ok(None),
        _ => {}
    }
    if trimmed.eq_ignore_ascii_case("n/a") || trimmed.eq_ignore_ascii_case("na") {
        return Ok(None);
    }
    parse_decimal(trimmed, locale).map(Some)
}

/// Detect locale by voting across the first ~50 numeric-looking `<td>`
/// cells in the document.
///
/// Algorithm: walk every cell, skip non-numeric ones, classify each as
/// "looks like dot-decimal" (last separator is `.`) or "looks like
/// comma-decimal" (last separator is `,`). Whichever bucket wins, that
/// locale wins. Default to `Dot` on tie or empty sample (with a
/// `tracing::warn!` for log visibility).
pub fn detect(dom: &Html) -> Result<Locale, ParserError> {
    let cell_sel = scraper::Selector::parse("td").expect("static selector parses");
    let mut dot_votes = 0u32;
    let mut comma_votes = 0u32;
    let mut sample = 0u32;
    for td in dom.select(&cell_sel) {
        if sample > 50 {
            break;
        }
        let text = td.text().collect::<String>();
        let t = text.trim();
        if t.is_empty() {
            continue;
        }
        // Crude numeric guard: starts with optional `-` then a digit.
        let first = match t.chars().next() {
            Some(c) => c,
            None => continue,
        };
        if !(first == '-' || first.is_ascii_digit()) {
            continue;
        }
        // Must consist of digits + . , - and whitespace only.
        if !t
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',' || c == '-' || c.is_whitespace())
        {
            continue;
        }
        // Need at least one separator to vote — single-digit cells like
        // `0` or `200` give us no signal.
        let last_dot = t.rfind('.');
        let last_comma = t.rfind(',');
        if last_dot.is_none() && last_comma.is_none() {
            continue;
        }
        sample += 1;
        match (last_dot, last_comma) {
            (Some(d), Some(c)) if d > c => dot_votes += 1,
            (Some(d), Some(c)) if c > d => comma_votes += 1,
            (Some(_), None) => dot_votes += 1,
            (None, Some(_)) => comma_votes += 1,
            _ => {}
        }
    }
    if sample < 5 {
        tracing::warn!(
            target: "phalanx_mt4_parser::locale",
            "small numeric sample ({sample} cells) — defaulting to Locale::Dot"
        );
        return Ok(Locale::Dot);
    }
    if comma_votes > dot_votes {
        Ok(Locale::Comma)
    } else {
        Ok(Locale::Dot)
    }
}

/// Format a Decimal under the given locale (helper for tests + later
/// renderers). NOT a public API contract — just for round-trip tests.
pub fn format_under_locale(value: Decimal, locale: Locale) -> String {
    let s = value.to_string();
    match locale {
        Locale::Dot => s,
        Locale::Comma => s.replace('.', ","),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn dom(html: &str) -> Html {
        Html::parse_document(html)
    }

    #[test]
    fn parse_decimal_dot_simple() {
        let v = parse_decimal("1234.56", Locale::Dot).unwrap();
        assert_eq!(v, Decimal::from_str("1234.56").unwrap());
    }

    #[test]
    fn parse_decimal_dot_with_thousand_separator() {
        let v = parse_decimal("1,234.56", Locale::Dot).unwrap();
        assert_eq!(v, Decimal::from_str("1234.56").unwrap());
    }

    #[test]
    fn parse_decimal_comma_simple() {
        let v = parse_decimal("1234,56", Locale::Comma).unwrap();
        assert_eq!(v, Decimal::from_str("1234.56").unwrap());
    }

    #[test]
    fn parse_decimal_comma_with_thousand_separator() {
        let v = parse_decimal("1.234,56", Locale::Comma).unwrap();
        assert_eq!(v, Decimal::from_str("1234.56").unwrap());
    }

    #[test]
    fn parse_decimal_strips_inner_whitespace() {
        let v = parse_decimal("1 234,56", Locale::Comma).unwrap();
        assert_eq!(v, Decimal::from_str("1234.56").unwrap());
    }

    #[test]
    fn parse_decimal_returns_err_on_garbage() {
        let err = parse_decimal("not-a-number", Locale::Dot).unwrap_err();
        assert!(matches!(err, ParserError::DecimalParse { .. }));
    }

    #[test]
    fn parse_decimal_negative() {
        let v = parse_decimal("-6733.85", Locale::Dot).unwrap();
        assert_eq!(v, Decimal::from_str("-6733.85").unwrap());
    }

    #[test]
    fn parse_decimal_optional_treats_dash_as_none() {
        assert_eq!(parse_decimal_optional("—", Locale::Dot).unwrap(), None);
        assert_eq!(parse_decimal_optional("-", Locale::Dot).unwrap(), None);
        assert_eq!(parse_decimal_optional("", Locale::Dot).unwrap(), None);
        assert_eq!(parse_decimal_optional("  ", Locale::Dot).unwrap(), None);
        assert_eq!(parse_decimal_optional("n/a", Locale::Dot).unwrap(), None);
    }

    #[test]
    fn parse_decimal_optional_passes_through_real_value() {
        let v = parse_decimal_optional("1.47", Locale::Dot).unwrap();
        assert_eq!(v, Some(Decimal::from_str("1.47").unwrap()));
    }

    #[test]
    fn detect_majority_dot() {
        let mut html = String::from("<html><body><table>");
        for v in ["1234.56", "100.00", "9876.40", "412.30", "1247.85", "10000.00"] {
            html.push_str(&format!("<tr><td>{v}</td></tr>"));
        }
        html.push_str("</table></body></html>");
        let locale = detect(&dom(&html)).unwrap();
        assert_eq!(locale, Locale::Dot);
    }

    #[test]
    fn detect_majority_comma() {
        let mut html = String::from("<html><body><table>");
        for v in ["1234,56", "100,00", "9876,40", "412,30", "1247,85", "10000,00"] {
            html.push_str(&format!("<tr><td>{v}</td></tr>"));
        }
        html.push_str("</table></body></html>");
        let locale = detect(&dom(&html)).unwrap();
        assert_eq!(locale, Locale::Comma);
    }

    #[test]
    fn detect_thousand_separated_comma_locale() {
        // 1.234,56 (comma is decimal, dot is thousand sep)
        let mut html = String::from("<html><body><table>");
        for v in ["1.234,56", "100,00", "9.876,40", "1.247,85", "10.000,00"] {
            html.push_str(&format!("<tr><td>{v}</td></tr>"));
        }
        html.push_str("</table></body></html>");
        let locale = detect(&dom(&html)).unwrap();
        assert_eq!(locale, Locale::Comma);
    }

    #[test]
    fn detect_defaults_to_dot_on_small_sample() {
        let html = "<html><body><table><tr><td>only-text</td></tr></table></body></html>";
        let locale = detect(&dom(html)).unwrap();
        assert_eq!(locale, Locale::Dot);
    }

    #[test]
    fn format_under_locale_round_trips_via_parse() {
        let v = Decimal::from_str("1234.56").unwrap();
        let dot = format_under_locale(v, Locale::Dot);
        assert_eq!(parse_decimal(&dot, Locale::Dot).unwrap(), v);
        let comma = format_under_locale(v, Locale::Comma);
        assert_eq!(parse_decimal(&comma, Locale::Comma).unwrap(), v);
    }
}
