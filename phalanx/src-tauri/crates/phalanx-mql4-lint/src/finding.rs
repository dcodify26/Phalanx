//! `LintFinding` — a single lint violation with Rust-diagnostic-style output.
//!
//! The shape is defined in CONTEXT.md §Look-ahead lint architecture and is
//! the public contract between `phalanx-mql4-lint` and all consumers
//! (CI binary, future `phalanx-mql4-gen` unit tests, IPC layer).

use std::ops::Range;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// One look-ahead lint violation found in a `.tera` template source file.
///
/// Output shape mirrors `rustc` diagnostics:
/// ```text
/// path/to/file.tera:12:5: [rule_id] message
///   help: suggestion text
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LintFinding {
    /// Source file the finding came from.
    pub file: PathBuf,
    /// 1-based line number (matches editor conventions).
    pub line: u32,
    /// 1-based column number.
    pub col: u32,
    /// Byte span of the offending token within the source string.
    pub span: Range<usize>,
    /// Stable rule identifier (e.g. `"banned_tokens"`, `"shift_guard"`).
    pub rule_id: &'static str,
    /// Human-readable description of the violation.
    pub message: String,
    /// Optional fix suggestion shown in CI logs.
    pub suggestion: Option<String>,
}

impl std::fmt::Display for LintFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}:{}:{}: [{}] {}",
            self.file.display(),
            self.line,
            self.col,
            self.rule_id,
            self.message,
        )?;
        if let Some(ref hint) = self.suggestion {
            write!(f, "\n  help: {hint}")?;
        }
        Ok(())
    }
}
