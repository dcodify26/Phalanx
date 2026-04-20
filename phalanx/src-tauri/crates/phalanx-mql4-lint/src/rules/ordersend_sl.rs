//! OrderSend-no-SL rule — `OrderSend` calls where the stoploss argument
//! (6th positional, 0-based index 5) is the literal `0`, `0.0`, `0.00`,
//! etc., are rejected.
//!
//! An EA with no stop-loss violates Phalanx's "no fantasy risk profiles"
//! thesis — the structural-risk filter would reject it at scoring time, but
//! catching it at the generator layer means broken EAs can never be written
//! to disk in the first place.
//!
//! Reference: CONTEXT.md §Expert Roundtable Review (OrderSend-no-SL added
//! by Trading Systems Engineer + Security Engineer); GEN-02 requirement.

use std::path::Path;

use regex::Regex;

use crate::LintFinding;
use super::banned_tokens::byte_offset_to_line_col;

fn ordersend_pattern() -> &'static Regex {
    static PAT: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    PAT.get_or_init(|| {
        // Match the OrderSend keyword plus the opening paren to locate the call.
        Regex::new(r"OrderSend\s*\(").expect("ordersend_sl pattern must compile")
    })
}

fn zero_literal_pattern() -> &'static Regex {
    static PAT: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    PAT.get_or_init(|| {
        // Matches a zero literal: 0, 0.0, 0.00, 0.0000, etc.
        Regex::new(r"^0(\.0*)?\s*$").expect("zero literal pattern must compile")
    })
}

/// Extract the top-level comma-separated arguments from a balanced paren list.
/// `input` should be the content between the outer `(` and `)` of the call.
fn split_top_level_args(input: &str) -> Vec<&str> {
    let mut args = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;

    for (i, ch) in input.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                args.push(&input[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    // Last argument (or entire string if no commas found)
    args.push(&input[start..]);
    args
}

/// Find the matching closing paren for an opening paren at `open_pos` in `src`.
/// Returns the byte index of the `)` or `None` if unbalanced.
fn find_closing_paren(src: &str, open_pos: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut depth = 0i32;
    for (i, &byte) in bytes.iter().enumerate().skip(open_pos) {
        match byte {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Check `src` for `OrderSend` calls with a zero stoploss argument.
pub fn check(src: &str, path: &Path) -> Vec<LintFinding> {
    let call_pat = ordersend_pattern();
    let zero_pat = zero_literal_pattern();
    let mut findings = Vec::new();

    for m in call_pat.find_iter(src) {
        // m.end() is the position just after `OrderSend\s*(` — i.e. after the `(`
        let open_paren = m.end() - 1; // position of the `(`
        let close_paren = match find_closing_paren(src, open_paren) {
            Some(p) => p,
            None => continue, // unbalanced — skip conservatively
        };

        let args_src = &src[open_paren + 1..close_paren];
        let args = split_top_level_args(args_src);

        // Stoploss is argument index 5 (0-based)
        let sl_arg = match args.get(5) {
            Some(a) => a.trim(),
            None => continue, // fewer than 6 args — not a standard OrderSend call
        };

        if zero_pat.is_match(sl_arg) {
            let (line, col) = byte_offset_to_line_col(src, m.start());
            findings.push(LintFinding {
                file: path.to_path_buf(),
                line,
                col,
                span: m.start()..close_paren + 1,
                rule_id: "ordersend_sl",
                message: "OrderSend stoploss argument (index 5) is literal zero — no stop-loss set"
                    .to_string(),
                suggestion: Some(
                    "OrderSend requires an explicit non-zero stoploss argument".to_string(),
                ),
            });
        }
    }

    findings
}
