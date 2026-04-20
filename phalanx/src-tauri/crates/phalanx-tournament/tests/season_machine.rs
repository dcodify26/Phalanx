//! Tests for the season state machine (phalanx_tournament::season).
//! Tests 1–5 per the 02-03-PLAN.md behavior spec.

mod common;

use phalanx_tournament::season::{advance, current_phase, AdvanceIntent, SeasonPhase, SeasonTransition};
use phalanx_tournament::error::TournamentError;

fn make_transition(from: SeasonPhase, to: SeasonPhase, intent: AdvanceIntent) -> SeasonTransition {
    SeasonTransition {
        at: common::ts("2024-01-01T00:00:00"),
        from,
        to,
        intent,
        actor: "user".into(),
        notes: None,
        formula_version: 1,
    }
}

/// Test 1 — empty history → Submissions.
#[test]
fn current_phase_of_empty_history_is_submissions() {
    assert_eq!(current_phase(&[]), SeasonPhase::Submissions);
}

/// Test 2 — valid transition Submissions → Backtesting.
#[test]
fn valid_transition_submissions_to_backtesting() {
    let result = advance(SeasonPhase::Submissions, AdvanceIntent::CloseSubmissions);
    assert_eq!(result.unwrap(), SeasonPhase::Backtesting);
}

/// Test 3 — invalid transition returns named error.
#[test]
fn invalid_transition_returns_named_error() {
    let result = advance(SeasonPhase::Submissions, AdvanceIntent::SelectTop3);
    match result {
        Err(TournamentError::InvalidTransition { from, intent }) => {
            assert_eq!(from, SeasonPhase::Submissions);
            assert_eq!(intent, AdvanceIntent::SelectTop3);
        }
        other => panic!("expected InvalidTransition, got {other:?}"),
    }
}

/// Test 4 — full happy path through all phases succeeds.
#[test]
fn full_path_through_all_phases_succeeds() {
    let steps = [
        (SeasonPhase::Submissions, AdvanceIntent::CloseSubmissions, SeasonPhase::Backtesting),
        (SeasonPhase::Backtesting, AdvanceIntent::FinishBacktests, SeasonPhase::Judging),
        (SeasonPhase::Judging, AdvanceIntent::OpenJudging, SeasonPhase::Top3Selection),
        (SeasonPhase::Top3Selection, AdvanceIntent::SelectTop3, SeasonPhase::ForwardTest),
        (SeasonPhase::ForwardTest, AdvanceIntent::AttachForwardTest, SeasonPhase::Settlement),
    ];
    for (from, intent, expected_to) in steps {
        let result = advance(from, intent).unwrap_or_else(|e| {
            panic!("advance({from:?}, {intent:?}) failed: {e:?}")
        });
        assert_eq!(result, expected_to, "from {from:?} intent {intent:?}");
    }
}

/// Test 5 — current_phase folds history correctly.
#[test]
fn current_phase_folds_history() {
    let history = vec![
        make_transition(SeasonPhase::Submissions, SeasonPhase::Backtesting, AdvanceIntent::CloseSubmissions),
        make_transition(SeasonPhase::Backtesting, SeasonPhase::Judging, AdvanceIntent::FinishBacktests),
        make_transition(SeasonPhase::Judging, SeasonPhase::Top3Selection, AdvanceIntent::OpenJudging),
        make_transition(SeasonPhase::Top3Selection, SeasonPhase::ForwardTest, AdvanceIntent::SelectTop3),
    ];
    assert_eq!(current_phase(&history), SeasonPhase::ForwardTest);
}

/// Bonus: Settlement → Submissions via Reopen intent.
#[test]
fn reopen_from_settlement_to_submissions() {
    let result = advance(SeasonPhase::Settlement, AdvanceIntent::Reopen);
    assert_eq!(result.unwrap(), SeasonPhase::Submissions);
}
