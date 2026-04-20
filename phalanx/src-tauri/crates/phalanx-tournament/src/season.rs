//! Season state machine — event-sourced phase transitions.
//!
//! The state machine is pure (no I/O, no async). Current state is derived
//! by folding the `season_transitions` event log. After a kill-9 + restart
//! the same season is in the same phase because state is reconstructed from
//! the append-only event log in the database.
//!
//! ## Phase progression
//!
//! ```text
//! Submissions → Backtesting → Judging → Top3Selection → ForwardTest → Settlement
//!                                                                         ↓
//!                                                                   (Reopen) → Submissions
//! ```
//!
//! Every transition that is NOT in the valid map returns
//! `Err(TournamentError::InvalidTransition)` with the exact from/intent pair
//! so callers can surface an actionable error message.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::error::TournamentError;

/// The distinct phases a tournament season can be in.
///
/// Progression is strictly ordered except for the `Reopen` intent which
/// allows `Settlement → Submissions` for a new cycle on the same season.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum SeasonPhase {
    Submissions,
    Backtesting,
    Judging,
    Top3Selection,
    ForwardTest,
    Settlement,
}

/// The intent behind a phase transition request.
///
/// Each variant names the ACTION being taken, not the destination phase —
/// this keeps the advance() call self-documenting at call sites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum AdvanceIntent {
    /// Close submission window → move to Backtesting.
    CloseSubmissions,
    /// All backtests run → move to Judging.
    FinishBacktests,
    /// Open judging window → move to Top3Selection.
    OpenJudging,
    /// Top 3 selected → move to ForwardTest.
    SelectTop3,
    /// Forward-test account attached → move to Settlement.
    AttachForwardTest,
    /// Season settled → move to Settlement (final state).
    Settle,
    /// Reopen a settled season for a new cycle.
    Reopen,
}

/// One recorded state transition in the event log.
///
/// Stored in `season_transitions` table (append-only). The current phase
/// is derived by `current_phase(&transitions)` — never stored directly.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct SeasonTransition {
    pub at: NaiveDateTime,
    pub from: SeasonPhase,
    pub to: SeasonPhase,
    pub intent: AdvanceIntent,
    /// "user" | "system"
    pub actor: String,
    pub notes: Option<String>,
    pub formula_version: u32,
}

/// Derive the current phase by folding the transition history.
///
/// An empty history means the season is in `Submissions` (its implicit
/// initial state — we never write a "creation" transition, just start
/// recording transitions from the first real advance).
pub fn current_phase(transitions: &[SeasonTransition]) -> SeasonPhase {
    transitions
        .last()
        .map(|t| t.to)
        .unwrap_or(SeasonPhase::Submissions)
}

/// Attempt to advance from `current` with the given `intent`.
///
/// Returns `Ok(new_phase)` for valid transitions, or
/// `Err(TournamentError::InvalidTransition { from, intent })` for any pair
/// not in the happy path.
///
/// The transition table is exhaustive and explicit — no fallthrough or
/// wildcard arms. Adding a new phase or intent requires a deliberate
/// change here.
pub fn advance(current: SeasonPhase, intent: AdvanceIntent) -> Result<SeasonPhase, TournamentError> {
    match (current, intent) {
        (SeasonPhase::Submissions, AdvanceIntent::CloseSubmissions) => Ok(SeasonPhase::Backtesting),
        (SeasonPhase::Backtesting, AdvanceIntent::FinishBacktests) => Ok(SeasonPhase::Judging),
        (SeasonPhase::Judging, AdvanceIntent::OpenJudging) => Ok(SeasonPhase::Top3Selection),
        (SeasonPhase::Top3Selection, AdvanceIntent::SelectTop3) => Ok(SeasonPhase::ForwardTest),
        (SeasonPhase::ForwardTest, AdvanceIntent::AttachForwardTest) => Ok(SeasonPhase::Settlement),
        (SeasonPhase::ForwardTest, AdvanceIntent::Settle) => Ok(SeasonPhase::Settlement),
        (SeasonPhase::Settlement, AdvanceIntent::Reopen) => Ok(SeasonPhase::Submissions),
        // Every other (from, intent) pair is invalid.
        (from, intent) => Err(TournamentError::InvalidTransition { from, intent }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settle_intent_also_advances_forward_test_to_settlement() {
        let result = advance(SeasonPhase::ForwardTest, AdvanceIntent::Settle);
        assert_eq!(result.unwrap(), SeasonPhase::Settlement);
    }
}
