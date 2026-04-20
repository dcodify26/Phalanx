//! Scoring service — Plan 02-01 placeholder.
//!
//! Plan 02-02 (Wave 2) OVERWRITES this file with the real implementation
//! (eager scoring on ingest, structural-risk-filter-before-scoring,
//! composite weighted formula, OOS-degradation penalty). The placeholder
//! exists so commands::scoring + AppError::Scoring can be wired in
//! Plan 02-01 Task 3 without Wave 2 having to edit shared files.

#![allow(dead_code)]

/// Pre-declared scoring formula version — Plan 02-02 OVERWRITES this
/// file and replaces the const with the real value tracked in
/// phalanx-scoring::version::SCORING_FORMULA_VERSION. Held here so the
/// commands::scoring stub can reference it without crossing the
/// service/crate boundary.
pub const SCORING_FORMULA_VERSION: u32 = 1;

#[allow(dead_code)]
pub(crate) fn _placeholder() {}
