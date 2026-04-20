//! Repository layer for `tournament_seasons`.
//!
//! Plan 02-03 Task 2 — overwrites the Plan 02-01 placeholder.
//!
//! A tournament season captures the metadata that governs one full run:
//! the locked symbol set, the IS+OOS window definition, walk-forward
//! window config, free-parameter cap, and the scoring formula version
//! frozen at creation (SCORE-06: changing the formula mid-season would
//! invalidate existing scores).
//!
//! Soft-delete via `deleted_at` is included per the FOUND-03 baseline
//! invariant — v1 doesn't surface a "delete season" UI, but the column
//! is there for future use and for `get_season` to honour.
//!
//! All queries use runtime `sqlx::query(...)` — the `.sqlx/` offline
//! cache stays empty until later phases opt into `sqlx::query!` macros.

use chrono::Utc;
use serde::Serialize;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::RepositoryError;

// ─── Row (read) ───────────────────────────────────────────────────────

/// One row from `tournament_seasons`.
///
/// Window columns are stored as ISO-8601 strings; consumers parse them
/// with `chrono::NaiveDateTime::parse_from_str` / `DateTime::parse_from_rfc3339`.
#[derive(Debug, Clone, Serialize)]
pub struct SeasonRow {
    pub id: String,
    pub name: String,
    /// JSON-serialised `Vec<String>` of MT4 symbol codes.
    pub locked_symbols_json: String,
    pub is_window_start: String,
    pub is_window_end: String,
    pub oos_window_start: String,
    pub oos_window_end: String,
    pub wfo_train_months: i64,
    pub wfo_test_months: i64,
    pub wfo_step_months: i64,
    pub free_parameter_cap: i64,
    pub modelling_quality_floor_pct: f64,
    pub scoring_formula_version: i64,
    pub created_at: String,
}

// ─── Input (write) ───────────────────────────────────────────────────

/// Input struct for creating a new tournament season.
pub struct SeasonInput<'a> {
    pub name: &'a str,
    /// JSON-serialised `Vec<String>` — caller serialises via `serde_json::to_string`.
    pub locked_symbols_json: &'a str,
    pub is_window_start: &'a str,
    pub is_window_end: &'a str,
    pub oos_window_start: &'a str,
    pub oos_window_end: &'a str,
    pub wfo_train_months: i64,
    pub wfo_test_months: i64,
    pub wfo_step_months: i64,
    pub free_parameter_cap: i64,
    pub modelling_quality_floor_pct: f64,
    pub scoring_formula_version: i64,
}

// ─── CRUD functions ──────────────────────────────────────────────────

/// Insert a new tournament season. Returns the new season's UUID (v7).
pub async fn create_season(
    pool: &SqlitePool,
    input: SeasonInput<'_>,
) -> Result<String, RepositoryError> {
    let id = Uuid::now_v7().to_string();
    let now = Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();

    sqlx::query(
        "INSERT INTO tournament_seasons (
            id, name, locked_symbols_json,
            is_window_start, is_window_end, oos_window_start, oos_window_end,
            wfo_train_months, wfo_test_months, wfo_step_months,
            free_parameter_cap, modelling_quality_floor_pct, scoring_formula_version,
            created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(input.name)
    .bind(input.locked_symbols_json)
    .bind(input.is_window_start)
    .bind(input.is_window_end)
    .bind(input.oos_window_start)
    .bind(input.oos_window_end)
    .bind(input.wfo_train_months)
    .bind(input.wfo_test_months)
    .bind(input.wfo_step_months)
    .bind(input.free_parameter_cap)
    .bind(input.modelling_quality_floor_pct)
    .bind(input.scoring_formula_version)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(id)
}

/// Fetch one season by ID (returns None if missing or soft-deleted).
pub async fn get_season(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<SeasonRow>, RepositoryError> {
    let row = sqlx::query(
        "SELECT id, name, locked_symbols_json,
                is_window_start, is_window_end, oos_window_start, oos_window_end,
                wfo_train_months, wfo_test_months, wfo_step_months,
                free_parameter_cap, modelling_quality_floor_pct, scoring_formula_version,
                created_at
         FROM tournament_seasons
         WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .map(|r| row_to_season(&r));

    Ok(row)
}

/// List all non-deleted seasons, newest first.
pub async fn list_seasons(pool: &SqlitePool) -> Result<Vec<SeasonRow>, RepositoryError> {
    let rows = sqlx::query(
        "SELECT id, name, locked_symbols_json,
                is_window_start, is_window_end, oos_window_start, oos_window_end,
                wfo_train_months, wfo_test_months, wfo_step_months,
                free_parameter_cap, modelling_quality_floor_pct, scoring_formula_version,
                created_at
         FROM tournament_seasons
         WHERE deleted_at IS NULL
         ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?
    .iter()
    .map(|r| row_to_season(r))
    .collect();

    Ok(rows)
}

/// Soft-delete a season by setting `deleted_at`.
///
/// Returns `true` if a row was updated, `false` if the season was not
/// found or already deleted.
pub async fn soft_delete_season(
    pool: &SqlitePool,
    id: &str,
) -> Result<bool, RepositoryError> {
    let now = Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
    let result = sqlx::query(
        "UPDATE tournament_seasons SET deleted_at = ?, updated_at = ?
         WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

fn row_to_season(r: &sqlx::sqlite::SqliteRow) -> SeasonRow {
    SeasonRow {
        id: r.get("id"),
        name: r.get("name"),
        locked_symbols_json: r.get("locked_symbols_json"),
        is_window_start: r.get("is_window_start"),
        is_window_end: r.get("is_window_end"),
        oos_window_start: r.get("oos_window_start"),
        oos_window_end: r.get("oos_window_end"),
        wfo_train_months: r.get("wfo_train_months"),
        wfo_test_months: r.get("wfo_test_months"),
        wfo_step_months: r.get("wfo_step_months"),
        free_parameter_cap: r.get("free_parameter_cap"),
        modelling_quality_floor_pct: r.get("modelling_quality_floor_pct"),
        scoring_formula_version: r.get("scoring_formula_version"),
        created_at: r.get("created_at"),
    }
}

// ─── Tests ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    async fn test_pool() -> (SqlitePool, TempDir) {
        let dir = TempDir::new().unwrap();
        let pool = crate::init_database(dir.path()).await.unwrap();
        (pool, dir)
    }

    fn sample_input() -> SeasonInput<'static> {
        SeasonInput {
            name: "Season Alpha",
            locked_symbols_json: r#"["XAUUSD","EURUSD"]"#,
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
        }
    }

    #[test]
    fn create_then_get_season_returns_same_row() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (pool, _dir) = test_pool().await;
            let id = create_season(&pool, sample_input()).await.unwrap();
            let row = get_season(&pool, &id).await.unwrap().expect("row should exist");
            assert_eq!(row.id, id);
            assert_eq!(row.name, "Season Alpha");
            assert_eq!(row.locked_symbols_json, r#"["XAUUSD","EURUSD"]"#);
            assert_eq!(row.scoring_formula_version, 1);
        });
    }

    #[test]
    fn list_seasons_orders_by_created_at_desc() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (pool, _dir) = test_pool().await;
            // Insert two seasons; the second should appear first in list.
            let _id1 = create_season(&pool, sample_input()).await.unwrap();
            // Small sleep to ensure distinct created_at timestamps.
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            let input2 = SeasonInput { name: "Season Beta", ..sample_input() };
            let id2 = create_season(&pool, input2).await.unwrap();
            let rows = list_seasons(&pool).await.unwrap();
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].id, id2, "newest season should be first");
        });
    }

    #[test]
    fn get_season_respects_soft_delete() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (pool, _dir) = test_pool().await;
            let id = create_season(&pool, sample_input()).await.unwrap();
            // Soft-delete it.
            let deleted = soft_delete_season(&pool, &id).await.unwrap();
            assert!(deleted);
            // get_season should now return None.
            let row = get_season(&pool, &id).await.unwrap();
            assert!(row.is_none(), "soft-deleted season should not be returned by get_season");
            // list_seasons should also exclude it.
            let rows = list_seasons(&pool).await.unwrap();
            assert!(rows.is_empty());
        });
    }
}
