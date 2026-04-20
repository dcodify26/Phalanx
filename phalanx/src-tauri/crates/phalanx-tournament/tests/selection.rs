//! Tests for top-3 selection (phalanx_tournament::selection).
//! Tests 19–21 per the 02-03-PLAN.md behavior spec.

mod common;

use phalanx_tournament::selection::{select_top_3, ScoredSubmission};

fn scored(id: &str, final_score: f64, positive: u32, total: u32) -> ScoredSubmission {
    ScoredSubmission {
        backtest_run_id: id.into(),
        final_score,
        positive_oos_window_count: positive,
        total_oos_window_count: total,
    }
}

/// Test 19 — only candidates with ≥70% positive OOS windows are eligible.
#[test]
fn select_top_3_filters_by_oos_positivity_gate() {
    let submissions = vec![
        // 3 qualifying (≥70%)
        scored("a", 0.90, 7, 10),  // 70%
        scored("b", 0.88, 8, 10),  // 80%
        scored("c", 0.85, 9, 10),  // 90%
        // 2 failing (<70%)
        scored("d", 0.99, 6, 10),  // 60% — very high score but fails gate
        scored("e", 0.95, 5, 10),  // 50% — high score, fails gate
    ];
    let result = select_top_3(&submissions, 0.70);
    assert_eq!(result.len(), 3);
    let ids: Vec<&str> = result.iter().map(|s| s.backtest_run_id.as_str()).collect();
    // Disqualified submissions must NOT appear
    assert!(!ids.contains(&"d"), "d should be excluded (60% OOS)");
    assert!(!ids.contains(&"e"), "e should be excluded (50% OOS)");
}

/// Test 20 — qualifying candidates sorted by final_score descending.
#[test]
fn select_top_3_orders_by_final_score_desc() {
    let submissions = vec![
        scored("low",  0.70, 8, 10),
        scored("high", 0.95, 9, 10),
        scored("mid",  0.82, 7, 10),
    ];
    let result = select_top_3(&submissions, 0.70);
    assert_eq!(result.len(), 3);
    assert_eq!(result[0].backtest_run_id, "high");
    assert_eq!(result[1].backtest_run_id, "mid");
    assert_eq!(result[2].backtest_run_id, "low");
}

/// Test 21 — fewer than 3 qualifying → returns whatever qualifies.
#[test]
fn select_top_3_returns_fewer_when_qualifying_less_than_3() {
    let submissions = vec![
        scored("a", 0.90, 8, 10),  // qualifies
        scored("b", 0.85, 7, 10),  // qualifies
        scored("c", 0.99, 6, 10),  // fails (60%)
        scored("d", 0.88, 5, 10),  // fails (50%)
    ];
    let result = select_top_3(&submissions, 0.70);
    assert_eq!(result.len(), 2, "expected exactly 2 qualifying, got {}", result.len());
}

/// Edge case — zero submissions returns empty.
#[test]
fn select_top_3_empty_input_returns_empty() {
    let result = select_top_3(&[], 0.70);
    assert!(result.is_empty());
}

/// Edge case — all zero total windows → treated as 0% positive (division guard).
#[test]
fn select_top_3_zero_total_windows_excluded() {
    // total = 0 → 0/0 positivity; should be excluded (not crash).
    let submissions = vec![scored("a", 0.99, 0, 0)];
    let result = select_top_3(&submissions, 0.70);
    assert!(result.is_empty(), "zero-total-window submission should be excluded");
}
