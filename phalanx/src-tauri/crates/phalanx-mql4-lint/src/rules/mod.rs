//! Look-ahead lint rules for MQL4 `.tera` templates.
//!
//! Each module exports a `check(src: &str, path: &Path) -> Vec<LintFinding>`.
//! Rules are pure functions with no I/O — they operate on source strings only.

pub mod banned_tokens;
pub mod ibarshift_zero;
pub mod ordersend_sl;
pub mod shift_guard;
