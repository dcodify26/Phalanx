//! `phalanx-mql4-lint` — pure look-ahead lint for MQL4 `.tera` templates.
//!
//! # Architecture
//!
//! Pure crate: no I/O, no async, no Tauri. Follows the same pure-crate
//! discipline as `phalanx-scoring` and `phalanx-tournament`. The service
//! layer (`services::generate`) and the CI binary (`src/bin/lint.rs`) own
//! all file I/O.
//!
//! # Usage
//!
//! ```rust,no_run
//! use std::path::Path;
//! use phalanx_mql4_lint::lint_template;
//!
//! let src = std::fs::read_to_string("template.tera").unwrap();
//! let findings = lint_template(&src, Path::new("template.tera"));
//! for f in &findings {
//!     eprintln!("{f}");
//! }
//! ```

#![forbid(unsafe_code)]

mod finding;
pub mod rules;

pub use finding::LintFinding;

use std::path::Path;

/// Lint a single MQL4 `.tera` template source string.
///
/// Runs all four rules and returns findings sorted by (line, col).
/// The `path` argument is embedded into each `LintFinding` for display
/// in CI logs — it does not need to exist on disk.
///
/// Returns an empty `Vec` if the template is clean.
pub fn lint_template(src: &str, path: &Path) -> Vec<LintFinding> {
    let mut findings = Vec::new();

    findings.extend(rules::banned_tokens::check(src, path));
    findings.extend(rules::shift_guard::check(src, path));
    findings.extend(rules::ibarshift_zero::check(src, path));
    findings.extend(rules::ordersend_sl::check(src, path));

    // Sort by (line, col) for deterministic CI output
    findings.sort_by_key(|f| (f.line, f.col));

    findings
}
