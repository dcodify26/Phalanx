//! Scoring formula version constant.
//!
//! `SCORING_FORMULA_VERSION` is stored in every `scores` table row so
//! historical scores remain reproducible even after the formula changes.
//!
//! **Bumping is a deliberate Phase 2.x ticket, not Phase 2 work.** Any
//! bump in this file during Phase 2 is a breaking-change action that
//! forces re-scoring of all existing rows. Do not bump casually.

/// Version of the composite scoring formula used to produce a score.
/// Starts at 1 for v1. Hand-bumped only.
pub const SCORING_FORMULA_VERSION: u32 = 1;
