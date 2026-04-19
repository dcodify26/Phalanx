//! Phalanx shared domain types.
//!
//! This is the leaf crate of the workspace — it depends on NO sibling
//! `phalanx-*` crates. Plans 02–04 will populate it with concrete types
//! (`Account`, `BacktestRun`, `Methodology`, `OnboardingStep`, etc.).

#![forbid(unsafe_code)]

/// Plan-00-01 placeholder so the crate compiles cleanly.
/// Removed in Plan 03 once real domain types land.
pub fn placeholder() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_runs() {
        placeholder();
    }
}
