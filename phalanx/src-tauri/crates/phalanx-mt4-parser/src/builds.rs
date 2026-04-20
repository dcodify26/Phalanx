//! MT4 build version detection.
//!
//! Scans the document title + first ~10 cells for "Build NNNN" patterns
//! (zero regex deps — byte-find + digit accumulator). Returns
//! `Some(Mt4Build::Known { build })` when found; the orchestrator
//! promotes `None` to `Mt4Build::Unknown`.

use phalanx_domain::Mt4Build;
use scraper::{Html, Selector};

pub fn detect(dom: &Html) -> Option<Mt4Build> {
    // Inspect the title first (cheapest), then the first ~10 cells.
    let title_sel = Selector::parse("title").ok()?;
    if let Some(t) = dom.select(&title_sel).next() {
        let text = t.text().collect::<String>();
        if let Some(build) = scan_for_build(&text) {
            return Some(Mt4Build::Known { build });
        }
    }
    let td_sel = Selector::parse("td").ok()?;
    for (idx, td) in dom.select(&td_sel).enumerate() {
        if idx > 10 {
            break;
        }
        let text = td.text().collect::<String>();
        if let Some(build) = scan_for_build(&text) {
            return Some(Mt4Build::Known { build });
        }
    }
    None
}

/// Find the integer following the literal "Build " (case-sensitive,
/// matches MT4's emission). Returns the first match or None.
fn scan_for_build(text: &str) -> Option<u32> {
    let bytes = text.as_bytes();
    let needle = b"Build ";
    let start = bytes
        .windows(needle.len())
        .position(|w| w == needle)?;
    let mut i = start + needle.len();
    let mut digits = String::new();
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_digit() {
            digits.push(c);
            i += 1;
        } else {
            break;
        }
    }
    digits.parse::<u32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn dom(html: &str) -> Html {
        Html::parse_document(html)
    }

    #[test]
    fn detects_build_in_broker_cell() {
        let html =
            "<html><body><table><tr><td>Phalanx EA</td></tr><tr><td>IC Markets-Demo (Build 1380)</td></tr></table></body></html>";
        assert_eq!(detect(&dom(html)), Some(Mt4Build::Known { build: 1380 }));
    }

    #[test]
    fn detects_build_in_title() {
        let html = "<html><head><title>MT4 Build 1170 report</title></head><body></body></html>";
        assert_eq!(detect(&dom(html)), Some(Mt4Build::Known { build: 1170 }));
    }

    #[test]
    fn returns_none_when_absent() {
        let html = "<html><body><table><tr><td>no build here</td></tr></table></body></html>";
        assert_eq!(detect(&dom(html)), None);
    }
}
