//! MQL4 Expert Advisor template renderer (Tera-based).
//!
//! Phase 3 implements the full renderer. Plan 03-02 (Wave 2) fills this
//! module with the real Tera-based generation engine.
//!
//! ## Lint
//!
//! The look-ahead lint that was previously stubbed here as a `bin/lint.rs`
//! binary now lives in the dedicated `phalanx-mql4-lint` crate (Plan 03-01).
//! Import it as:
//! ```toml
//! [dependencies]
//! phalanx-mql4-lint = { path = "../phalanx-mql4-lint" }
//! ```

#![forbid(unsafe_code)]

pub fn placeholder() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_runs() {
        placeholder();
    }
}
