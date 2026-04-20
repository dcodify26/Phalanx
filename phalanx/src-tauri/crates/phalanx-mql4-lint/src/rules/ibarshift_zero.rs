//! iBarShift-zero rule — `iBarShift(sym, tf, 0)` passes the Unix epoch
//! (midnight 1970-01-01) as a datetime, which returns bar index 0 in all
//! meaningful history ranges, silently producing wrong shift values.
//!
//! The third argument to `iBarShift` MUST NOT be the literal `0`. Pass
//! `Time[1]` or a computed datetime expression instead.
//!
//! Reference: RESEARCH.md §Section 4 Tier-1 rules; GEN-03 requirement.

use std::path::Path;

use regex::Regex;

use crate::LintFinding;
use super::banned_tokens::byte_offset_to_line_col;

fn pattern() -> &'static Regex {
    static PAT: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    PAT.get_or_init(|| {
        // Match: iBarShift(any, any, 0) or iBarShift(any, any, 0, ...)
        // The third argument (after two mandatory comma-separated args) must
        // not be literal `0`. We use [^,]+ for the first two args to skip
        // nested commas inside function calls (conservative: no nesting support,
        // which is fine for the templates Phalanx generates).
        Regex::new(r"iBarShift\s*\([^,]+,\s*[^,]+,\s*0\s*[,)]")
            .expect("ibarshift_zero regex must compile")
    })
}

/// Check `src` for `iBarShift` calls with literal `0` as the third argument.
pub fn check(src: &str, path: &Path) -> Vec<LintFinding> {
    let pat = pattern();
    let mut findings = Vec::new();

    for m in pat.find_iter(src) {
        let (line, col) = byte_offset_to_line_col(src, m.start());
        findings.push(LintFinding {
            file: path.to_path_buf(),
            line,
            col,
            span: m.range(),
            rule_id: "ibarshift_zero",
            message: format!(
                "`{}` passes literal 0 as datetime to iBarShift (Unix epoch — always returns bar 0)",
                m.as_str().trim_end_matches(|c: char| c == ',' || c.is_whitespace())
            ),
            suggestion: Some(
                "Pass Time[1] or a computed datetime, not literal 0".to_string(),
            ),
        });
    }

    findings
}
