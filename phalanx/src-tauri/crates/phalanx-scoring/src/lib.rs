//! Composite scoring engine.
//!
//! Plan 02-02 implements the full scoring pipeline: Log R², Sharpe, Sortino,
//! Calmar, Ulcer, monthly-consistency, tail-risk, OOS-degradation penalty.
//!
//! This file provides the PUBLIC API CONTRACT that Plan 02-03
//! (tournament engine) depends on. Plan 02-02 fills the real
//! implementation bodies; the type signatures here MUST NOT change
//! once Plan 02-02 lands.
//!
//! ## Formula version
//!
//! `SCORING_FORMULA_VERSION` is pre-declared here so Plans 02-02 and
//! 02-03 share the same constant. Bumped by hand when the composite
//! formula changes — never automatically.

#![forbid(unsafe_code)]

pub mod compose;
pub mod structural_risk;

/// Scoring formula version. Bump by hand when the composite formula changes.
pub const SCORING_FORMULA_VERSION: u32 = 1;

pub use compose::{score_report, ScoreBreakdown, ScoreOutcome, SubmissionMode};
pub use structural_risk::{run_structural_filter, RiskFilterCheck, RiskFilterReport};
