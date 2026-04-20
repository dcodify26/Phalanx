//! Repository layer for `season_transitions`.
//!
//! Plan 02-03 Task 2 — overwrites the Plan 02-01 placeholder.
//!
//! The `season_transitions` table is an append-only event log.  The
//! current season phase is NEVER stored directly — it is always derived
//! by calling `phalanx_tournament::current_phase(&transitions)` on the
//! rows returned by `list_for_season`.  This is the event-sourced
//! pattern from TOURN-01 + TOURN-09.
//!
//! `append_transition` is the ONLY write path — there is no update/delete.
//! `list_for_season` orders by `at ASC` so the fold sees events in
//! chronological order, which is the contract required by
//! `phalanx_tournament::current_phase`.
//!
//! All queries use runtime `sqlx::query(...)` — the `.sqlx/` offline
//! cache stays empty until later phases opt into `sqlx::query!` macros.

use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::RepositoryError;

// ─── Row (read) ───────────────────────────────────────────────────────

/// One row from `season_transitions`.
#[derive(Debug, Clone)]
pub struct TransitionRow {
    pub id: String,
    pub season_id: String,
    /// ISO-8601 timestamp.
    pub at: String,
    /// `SeasonPhase` variant in snake_case (e.g. `"submissions"`).
    pub from_phase: String,
    /// `SeasonPhase` variant in snake_case.
    pub to_phase: String,
    /// `AdvanceIntent` variant in snake_case.
    pub intent: String,
    /// `"user"` or `"system"`.
    pub actor: String,
    pub notes: Option<String>,
    pub formula_version: i64,
    pub created_at: String,
}

// ─── Input (write) ───────────────────────────────────────────────────

/// Input for appending one transition event.
pub struct TransitionInput<'a> {
    pub season_id: &'a str,
    /// ISO-8601 timestamp of when this transition was recorded.
    pub at: &'a str,
    pub from_phase: &'a str,
    pub to_phase: &'a str,
    pub intent: &'a str,
    pub actor: &'a str,
    pub notes: Option<&'a str>,
    pub formula_version: i64,
}

// ─── Functions ───────────────────────────────────────────────────────

/// Append one transition event to the log. Returns the new row's UUID.
pub async fn append_transition(
    pool: &SqlitePool,
    input: TransitionInput<'_>,
) -> Result<String, RepositoryError> {
    let id = Uuid::now_v7().to_string();

    sqlx::query(
        "INSERT INTO season_transitions
            (id, season_id, at, from_phase, to_phase, intent, actor, notes, formula_version)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(input.season_id)
    .bind(input.at)
    .bind(input.from_phase)
    .bind(input.to_phase)
    .bind(input.intent)
    .bind(input.actor)
    .bind(input.notes)
    .bind(input.formula_version)
    .execute(pool)
    .await?;

    Ok(id)
}

/// List all transition events for a season in chronological order (ASC).
///
/// The caller feeds the returned slice directly to
/// `phalanx_tournament::current_phase` to derive the live season phase.
pub async fn list_for_season(
    pool: &SqlitePool,
    season_id: &str,
) -> Result<Vec<TransitionRow>, RepositoryError> {
    let rows = sqlx::query(
        "SELECT id, season_id, at, from_phase, to_phase, intent, actor, notes,
                formula_version, created_at
         FROM season_transitions
         WHERE season_id = ?
         ORDER BY at ASC",
    )
    .bind(season_id)
    .fetch_all(pool)
    .await?
    .iter()
    .map(|r| row_to_transition(r))
    .collect();

    Ok(rows)
}

fn row_to_transition(r: &sqlx::sqlite::SqliteRow) -> TransitionRow {
    TransitionRow {
        id: r.get("id"),
        season_id: r.get("season_id"),
        at: r.get("at"),
        from_phase: r.get("from_phase"),
        to_phase: r.get("to_phase"),
        intent: r.get("intent"),
        actor: r.get("actor"),
        notes: r.get("notes"),
        formula_version: r.get("formula_version"),
        created_at: r.get("created_at"),
    }
}

// ─── Tests ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tournament_seasons::{create_season, SeasonInput};
    use tempfile::TempDir;

    async fn test_pool() -> (SqlitePool, TempDir) {
        let dir = TempDir::new().unwrap();
        let pool = crate::init_database(dir.path()).await.unwrap();
        (pool, dir)
    }

    async fn mk_season(pool: &SqlitePool) -> String {
        create_season(
            pool,
            SeasonInput {
                name: "Test Season",
                locked_symbols_json: r#"["XAUUSD"]"#,
                is_window_start: "2020-01-01T00:00:00Z",
                is_window_end: "2023-01-01T00:00:00Z",
                oos_window_start: "2023-01-01T00:00:00Z",
                oos_window_end: "2024-01-01T00:00:00Z",
                wfo_train_months: 12,
                wfo_test_months: 3,
                wfo_step_months: 3,
                free_parameter_cap: 5,
                modelling_quality_floor_pct: 90.0,
                scoring_formula_version: 1,
            },
        )
        .await
        .unwrap()
    }

    #[test]
    fn append_then_list_transitions_for_season_chronological() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (pool, _dir) = test_pool().await;
            let season_id = mk_season(&pool).await;

            append_transition(
                &pool,
                TransitionInput {
                    season_id: &season_id,
                    at: "2024-01-01T10:00:00Z",
                    from_phase: "submissions",
                    to_phase: "backtesting",
                    intent: "close_submissions",
                    actor: "user",
                    notes: None,
                    formula_version: 1,
                },
            )
            .await
            .unwrap();

            append_transition(
                &pool,
                TransitionInput {
                    season_id: &season_id,
                    at: "2024-02-01T10:00:00Z",
                    from_phase: "backtesting",
                    to_phase: "judging",
                    intent: "finish_backtests",
                    actor: "system",
                    notes: Some("automated trigger"),
                    formula_version: 1,
                },
            )
            .await
            .unwrap();

            let rows = list_for_season(&pool, &season_id).await.unwrap();
            assert_eq!(rows.len(), 2);
            // chronological order: first transition is Submissions → Backtesting.
            assert_eq!(rows[0].from_phase, "submissions");
            assert_eq!(rows[0].to_phase, "backtesting");
            assert_eq!(rows[1].from_phase, "backtesting");
            assert_eq!(rows[1].to_phase, "judging");
            assert_eq!(rows[1].notes, Some("automated trigger".into()));
        });
    }

    #[test]
    fn list_transitions_for_unknown_season_returns_empty() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (pool, _dir) = test_pool().await;
            let rows = list_for_season(&pool, "non-existent-id").await.unwrap();
            assert!(rows.is_empty());
        });
    }
}
