//! Banned-token rule — rejects identifiers and expressions that read the
//! current unconfirmed bar, which causes look-ahead bias in MT4 backtests.
//!
//! Banned tokens:
//!   - Array accesses on current bar: `Close[0]`, `Open[0]`, `High[0]`,
//!     `Low[0]`, `Volume[0]`
//!   - iXxx series functions with shift=0: `iClose(..,0)`, `iOpen(..,0)`,
//!     `iHigh(..,0)`, `iLow(..,0)`
//!   - Live spread reads: `Bid`, `Ask`
//!
//! Reference: RESEARCH.md §Section 4 Tier-1 rules; GEN-02 requirement.

use std::path::Path;

use regex::Regex;

use crate::LintFinding;

/// Compile all banned-token patterns once (lazy_static via std::sync::OnceLock).
fn patterns() -> &'static Vec<Regex> {
    static PATTERNS: std::sync::OnceLock<Vec<Regex>> = std::sync::OnceLock::new();
    PATTERNS.get_or_init(|| {
        // Each pattern corresponds to a banned token. Case-sensitive for
        // MQL4 identifiers (MQL4 is case-sensitive).
        let raw: &[&str] = &[
            // Array accesses on bar index 0 (current unconfirmed bar)
            r"Close\[0\]",
            r"Open\[0\]",
            r"High\[0\]",
            r"Low\[0\]",
            r"Volume\[0\]",
            // iXxx series functions with explicit shift=0
            // Matches: iClose(any args, 0) — last arg is the shift
            r"iClose\s*\([^)]*,\s*0\s*\)",
            r"iOpen\s*\([^)]*,\s*0\s*\)",
            r"iHigh\s*\([^)]*,\s*0\s*\)",
            r"iLow\s*\([^)]*,\s*0\s*\)",
            // Live spread reads — valid in live trading, bias in backtests
            r"\bBid\b",
            r"\bAsk\b",
        ];
        raw.iter()
            .map(|p| Regex::new(p).expect("banned_tokens regex must compile"))
            .collect()
    })
}

/// Check `src` for banned current-bar / live-spread tokens.
pub fn check(src: &str, path: &Path) -> Vec<LintFinding> {
    let pats = patterns();
    let mut findings = Vec::new();

    for pat in pats {
        for m in pat.find_iter(src) {
            let (line, col) = byte_offset_to_line_col(src, m.start());
            findings.push(LintFinding {
                file: path.to_path_buf(),
                line,
                col,
                span: m.range(),
                rule_id: "banned_tokens",
                message: format!(
                    "look-ahead token `{}` reads the current unconfirmed bar or live spread",
                    m.as_str()
                ),
                suggestion: Some(
                    "Use shift >= 1 (e.g. Close[1]) or a closed-bar snapshot".to_string(),
                ),
            });
        }
    }

    findings
}

/// Convert a 0-based byte offset in `src` to (1-based line, 1-based col).
pub(crate) fn byte_offset_to_line_col(src: &str, offset: usize) -> (u32, u32) {
    let before = &src[..offset.min(src.len())];
    let line = before.bytes().filter(|&b| b == b'\n').count() as u32 + 1;
    let col = match before.rfind('\n') {
        Some(nl_pos) => (offset - nl_pos) as u32,
        None => offset as u32 + 1,
    };
    (line, col)
}
