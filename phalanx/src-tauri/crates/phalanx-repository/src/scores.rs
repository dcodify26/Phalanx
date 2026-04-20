//! Repository writes + reads for the `scores` table.
//!
//! Plan 02-02 Task 2 — the contract that `services::scoring` calls after
//! `phalanx_scoring::score_report` produces a `ScoreOutcome`.
//!
//! The scoring crate serialises the outcome to JSON; this module stores the
//! pre-serialised blob plus the numeric summary columns used for leaderboard
//! sorting without JSON parsing.
//!
//! Pattern: same borrowed-input + UUID-v7 generation as `backtest_runs`.

// The tuple types used in `sqlx::query_as` rows are intentionally long
// (10 columns each). Extracting a `type RawTuple = ...` alias would
// make the code less, not more, readable at the call sites.
#![allow(clippy::type_complexity)]

use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::RepositoryError;

// ─── Input shape ────────────────────────────────────────────────────

/// All fields needed to write one row into `scores`.
///
/// The service layer builds this from the `ScoreOutcome` produced by the
/// pure scoring crate. All JSON blobs are pre-serialised strings so this
/// module stays free of any `phalanx-scoring` type imports.
pub struct ScoreInput<'a> {
    pub backtest_run_id: &'a str,
    pub formula_version: u32,
    /// `"lab"` or `"tournament"` — must match the CHECK constraint.
    pub mode: &'a str,
    /// `"scored"`, `"rejected_structural"`, or `"rejected_trade_count"`.
    pub outcome: &'a str,
    /// IS composite score — `None` on rejection.
    pub is_score: Option<f64>,
    /// Final composite score (after OOS-degradation) — `None` on rejection.
    pub final_score: Option<f64>,
    /// Full `ScoreBreakdown` (or rejection detail) serialised to JSON.
    pub breakdown_json: &'a str,
    /// `Some(true)` if structural filter passed, `Some(false)` if failed,
    /// `None` if filter was not run.
    pub structural_filter_passed: Option<bool>,
}

// ─── Output shape ───────────────────────────────────────────────────

/// Read shape — mirrors the `scores` table columns.
///
/// `breakdown_json` holds the raw JSON blob; callers deserialise into
/// `phalanx_scoring::ScoreBreakdown` when they need typed access.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreRow {
    pub id: String,
    pub backtest_run_id: String,
    pub formula_version: u32,
    pub mode: String,
    pub outcome: String,
    pub is_score: Option<f64>,
    pub final_score: Option<f64>,
    pub breakdown_json: String,
    pub structural_filter_passed: Option<bool>,
    pub created_at: String,
}

// ─── Public API ─────────────────────────────────────────────────────

/// Insert one score row. Returns the freshly-minted UUID v7 ID as a string.
///
/// The UNIQUE constraint on `(backtest_run_id, formula_version)` means
/// re-scoring the same run at the same formula version returns a
/// `RepositoryError::Sqlx(_)`. The service layer decides whether that
/// is a race or a programming bug.
pub async fn insert_score(
    pool: &SqlitePool,
    input: ScoreInput<'_>,
) -> Result<String, RepositoryError> {
    let id = Uuid::now_v7().to_string();
    let structural_filter_int: Option<i64> =
        input.structural_filter_passed.map(|b| if b { 1 } else { 0 });

    sqlx::query(
        "INSERT INTO scores (\
            id, backtest_run_id, formula_version, mode, outcome, \
            is_score, final_score, breakdown_json, structural_filter_passed\
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )
    .bind(&id)
    .bind(input.backtest_run_id)
    .bind(input.formula_version as i64)
    .bind(input.mode)
    .bind(input.outcome)
    .bind(input.is_score)
    .bind(input.final_score)
    .bind(input.breakdown_json)
    .bind(structural_filter_int)
    .execute(pool)
    .await?;

    Ok(id)
}

/// Fetch the score for a given `(run_id, formula_version)` pair.
///
/// Returns `None` if not found or soft-deleted.
pub async fn get_score_by_run_id(
    pool: &SqlitePool,
    run_id: &str,
    formula_version: u32,
) -> Result<Option<ScoreRow>, RepositoryError> {
    let row: Option<(String, String, i64, String, String, Option<f64>, Option<f64>, String, Option<i64>, String)> =
        sqlx::query_as(
            "SELECT id, backtest_run_id, formula_version, mode, outcome, \
                    is_score, final_score, breakdown_json, structural_filter_passed, created_at \
             FROM scores \
             WHERE backtest_run_id = ?1 AND formula_version = ?2 AND deleted_at IS NULL",
        )
        .bind(run_id)
        .bind(formula_version as i64)
        .fetch_optional(pool)
        .await?;

    Ok(row.map(
        |(id, backtest_run_id, fv, mode, outcome, is_score, final_score, breakdown_json, sfp, created_at)| {
            ScoreRow {
                id,
                backtest_run_id,
                formula_version: fv as u32,
                mode,
                outcome,
                is_score,
                final_score,
                breakdown_json,
                structural_filter_passed: sfp.map(|v| v != 0),
                created_at,
            }
        },
    ))
}

/// List scores ordered by `created_at DESC`, up to `limit` rows.
///
/// Respects soft-delete. Used by the breakdown panel (Phase 2) and the
/// leaderboard (Phase 4 may extend with `ORDER BY final_score DESC`).
pub async fn list_scores(
    pool: &SqlitePool,
    limit: u32,
) -> Result<Vec<ScoreRow>, RepositoryError> {
    let rows: Vec<(String, String, i64, String, String, Option<f64>, Option<f64>, String, Option<i64>, String)> =
        sqlx::query_as(
            "SELECT id, backtest_run_id, formula_version, mode, outcome, \
                    is_score, final_score, breakdown_json, structural_filter_passed, created_at \
             FROM scores \
             WHERE deleted_at IS NULL \
             ORDER BY created_at DESC \
             LIMIT ?1",
        )
        .bind(limit as i64)
        .fetch_all(pool)
        .await?;

    Ok(rows
        .into_iter()
        .map(|(id, backtest_run_id, fv, mode, outcome, is_score, final_score, breakdown_json, sfp, created_at)| {
            ScoreRow {
                id,
                backtest_run_id,
                formula_version: fv as u32,
                mode,
                outcome,
                is_score,
                final_score,
                breakdown_json,
                structural_filter_passed: sfp.map(|v| v != 0),
                created_at,
            }
        })
        .collect())
}

// ─── Tests ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::init_database;
    use tempfile::TempDir;

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("build tokio rt")
    }

    /// Insert a minimal backtest_runs row so the scores tests can satisfy
    /// the logical FK (backtest_run_id references backtest_runs.id).
    async fn insert_stub_run(pool: &SqlitePool, run_id: &str) {
        sqlx::query(
            "INSERT INTO backtest_runs (\
                id, source_hash, source_path, encoding, locale, broker_label, \
                symbol, period_label, period_start, period_end, modelling_quality_pct, \
                initial_deposit, total_net_profit, gross_profit, gross_loss, \
                absolute_drawdown, maximal_drawdown_abs, maximal_drawdown_pct, \
                relative_drawdown_pct, relative_drawdown_abs, total_trades, spread_label, \
                trades_json, equity_points_json\
             ) VALUES (?1, ?2, ?3, 'utf-8', 'dot', 'Stub Broker', \
                       'XAUUSD', 'H1', '2014-01-01T00:00:00', '2024-01-01T00:00:00', 99.9, \
                       '10000.00', '1000.00', '1000.00', '0.00', \
                       '0.00', '500.00', 5.0, 5.0, '500.00', 200, 'Current', '[]', '[]')",
        )
        .bind(run_id)
        .bind(format!("hash-{run_id}"))
        .bind(format!("/tmp/{run_id}.htm"))
        .execute(pool)
        .await
        .expect("stub backtest_runs row");
    }

    fn score_input(run_id: &str) -> ScoreInput<'_> {
        ScoreInput {
            backtest_run_id: run_id,
            formula_version: 1,
            mode: "lab",
            outcome: "scored",
            is_score: Some(0.75),
            final_score: Some(0.75),
            breakdown_json: r#"{"formula_version":1}"#,
            structural_filter_passed: Some(true),
        }
    }

    /// Test 1: insert_score_then_get_returns_same_row
    #[test]
    fn insert_score_then_get_returns_same_row() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();
            let run_id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1";
            insert_stub_run(&pool, run_id).await;

            let id = insert_score(&pool, score_input(run_id)).await.unwrap();
            let row = get_score_by_run_id(&pool, run_id, 1)
                .await
                .unwrap()
                .expect("row should exist");

            assert_eq!(row.id, id);
            assert_eq!(row.backtest_run_id, run_id);
            assert_eq!(row.formula_version, 1);
            assert_eq!(row.mode, "lab");
            assert_eq!(row.outcome, "scored");
            assert!((row.is_score.unwrap() - 0.75).abs() < 1e-9);
            assert!((row.final_score.unwrap() - 0.75).abs() < 1e-9);
            assert_eq!(row.structural_filter_passed, Some(true));
        });
    }

    /// Test 2: insert_duplicate_run_id_formula_version_errors
    #[test]
    fn insert_duplicate_run_id_formula_version_errors() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();
            let run_id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa2";
            insert_stub_run(&pool, run_id).await;

            insert_score(&pool, score_input(run_id)).await.unwrap();
            let second = insert_score(&pool, score_input(run_id)).await;
            assert!(
                second.is_err(),
                "expected UNIQUE constraint error on duplicate (run_id, formula_version)"
            );
        });
    }

    /// Test 3: list_scores_orders_by_created_at_desc
    #[test]
    fn list_scores_orders_by_created_at_desc() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();

            // Insert 3 rows with different run IDs (different formula_version avoids UNIQUE)
            for i in 1u32..=3 {
                let run_id = format!("run{:032}", i);
                insert_stub_run(&pool, &run_id).await;
                let input = ScoreInput {
                    backtest_run_id: &run_id,
                    formula_version: i,
                    mode: "lab",
                    outcome: "scored",
                    is_score: Some(i as f64 * 0.1),
                    final_score: Some(i as f64 * 0.1),
                    breakdown_json: "{}",
                    structural_filter_passed: Some(true),
                };
                insert_score(&pool, input).await.unwrap();
                // Small sleep to ensure distinct created_at timestamps
                tokio::time::sleep(tokio::time::Duration::from_millis(5)).await;
            }

            let rows = list_scores(&pool, 10).await.unwrap();
            assert_eq!(rows.len(), 3);
            // created_at DESC: row 3 is first
            assert!(
                rows[0].created_at >= rows[1].created_at,
                "expected DESC order: {} >= {}",
                rows[0].created_at,
                rows[1].created_at
            );
            assert!(rows[1].created_at >= rows[2].created_at);
        });
    }

    /// Test 4: get_score_by_run_id_respects_soft_delete
    #[test]
    fn get_score_by_run_id_respects_soft_delete() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();
            let run_id = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa4";
            insert_stub_run(&pool, run_id).await;

            let id = insert_score(&pool, score_input(run_id)).await.unwrap();

            // Soft-delete the row
            sqlx::query(
                "UPDATE scores SET deleted_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = ?1",
            )
            .bind(&id)
            .execute(&pool)
            .await
            .unwrap();

            let result = get_score_by_run_id(&pool, run_id, 1).await.unwrap();
            assert!(result.is_none(), "soft-deleted row should not be returned");
        });
    }
}
