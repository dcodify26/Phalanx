//! Shift-guard rule — MQL4 indicator calls with a literal shift argument of 0
//! read the current unconfirmed bar and introduce look-ahead bias.
//!
//! Rule: the last positional argument to the iXxx indicator series functions
//! (iClose, iOpen, iHigh, iLow, iATR, iMA, iBands, iRSI, iMACD) MUST be a
//! literal integer >= 1. If it is a literal 0, emit a finding. If the last
//! argument is an identifier (variable), emit NO finding — the schema-layer
//! `shift_literal` parameter kind owns the variable case.
//!
//! Reference: RESEARCH.md §Section 4 Tier-1 rules; GEN-03 requirement.

use std::path::Path;

use regex::Regex;

use crate::LintFinding;
use super::banned_tokens::byte_offset_to_line_col;

fn pattern() -> &'static Regex {
    static PAT: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    PAT.get_or_init(|| {
        // Match: iXxx(..., DIGITS) where DIGITS is the last positional arg.
        // We check whether DIGITS parses to 0. Variable args (non-digit last
        // token) are skipped — schema-layer shift_literal kind owns those.
        //
        // Pattern: i(FuncName)\s*\( ... ,\s*(\d+)\s*\)
        // We use a permissive match of the argument list up to the last `,\s*DIGITS\s*)`.
        Regex::new(
            r"i(?:Close|Open|High|Low|ATR|MA|Bands|RSI|MACD)\s*\([^)]*,\s*(\d+)\s*\)"
        )
        .expect("shift_guard regex must compile")
    })
}

/// Check `src` for indicator calls with a literal shift argument of 0.
pub fn check(src: &str, path: &Path) -> Vec<LintFinding> {
    let pat = pattern();
    let mut findings = Vec::new();

    for m in pat.find_iter(src) {
        // Extract captures to read the last numeric arg
        let caps = pat.captures(m.as_str()).unwrap();
        let shift_str = caps.get(1).map_or("", |c| c.as_str());
        let shift_val: u64 = match shift_str.parse() {
            Ok(v) => v,
            Err(_) => continue, // non-integer — conservative skip
        };
        if shift_val == 0 {
            let (line, col) = byte_offset_to_line_col(src, m.start());
            findings.push(LintFinding {
                file: path.to_path_buf(),
                line,
                col,
                span: m.range(),
                rule_id: "shift_guard",
                message: format!(
                    "indicator call `{}` uses shift=0 (current unconfirmed bar); look-ahead bias",
                    m.as_str()
                ),
                suggestion: Some(
                    "Use shift >= 1 to read a confirmed closed bar (e.g. iATR(NULL, 0, 14, 1))"
                        .to_string(),
                ),
            });
        }
    }

    findings
}
