//! **Phase-0 ARTIFACT — neutralised in Plan 01-02.**
//!
//! The `placeholder_backtest_runs` table existed only during Phase 0 so
//! the onboarding wizard could land the user in a populated Lab
//! placeholder before the real MT4 parser landed. Plan 01-02 ships
//! the real `backtest_runs` and `optimization_runs` tables and DROPs
//! the placeholder table in migration `20260420020000_backtest_runs.sql`.
//!
//! This module is preserved at the Rust API surface so call sites
//! introduced in Phase 0 continue to compile, but the functions are now
//! no-ops that mint a fresh UUID v7 and return immediately. They neither
//! read from nor write to any table, because the table they used is
//! gone.
//!
//! **Migration discipline:** the migration file
//! `20260420010000_placeholder_runs.sql` STAYS in repo. sqlx replays
//! every migration in timestamp order on a fresh install, so the
//! placeholder table is created and then immediately dropped.
//!
//! **Cleanup path (Phase 1.x):** delete this module entirely along with
//! its remaining call sites (the `services::sample_fixture` and the
//! onboarding integration test). Plan 01-02 deliberately defers that
//! to keep Plan 01-02's surface area focused on the real tables.

use sqlx::SqlitePool;
use uuid::Uuid;

use crate::RepositoryError;

/// Placeholder row shape preserved for source-compat with Phase 0 code.
///
/// No row of this shape is persisted in the database after Plan 01-02 —
/// the underlying table was dropped in migration `20260420020000`.
#[derive(Debug, Clone)]
pub struct PlaceholderBacktestRun {
    pub id: String,
    pub source_hash: String,
    pub label: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

/// **No-op since Plan 01-02.** Mints a fresh UUID v7 and returns it.
/// Does NOT touch any database table — the `placeholder_backtest_runs`
/// table was dropped in migration `20260420020000_backtest_runs.sql`.
///
/// Callers that need real persistence must use
/// `phalanx_repository::backtest_runs::insert_single_run` (Plan 01-02
/// Task 2) — that's the real ingest path now.
#[deprecated(
    since = "0.1.0",
    note = "table dropped in 20260420020000; use backtest_runs::insert_single_run"
)]
pub async fn insert_placeholder(
    _pool: &SqlitePool,
    _source_hash: [u8; 32],
    _label: &str,
) -> Result<Uuid, RepositoryError> {
    Ok(Uuid::now_v7())
}

/// **No-op since Plan 01-02.** Always returns 0 — the underlying table
/// no longer exists. Callers that need the count of imported runs must
/// use `phalanx_repository::backtest_runs::count`.
#[deprecated(
    since = "0.1.0",
    note = "table dropped in 20260420020000; use backtest_runs::count"
)]
pub async fn count_active(_pool: &SqlitePool) -> Result<i64, RepositoryError> {
    Ok(0)
}

#[cfg(test)]
mod tests {
    #![allow(deprecated)]
    use super::*;
    use crate::init_database;
    use tempfile::TempDir;

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    /// Post Plan 01-02 the function is a no-op: it mints a UUID v7
    /// without writing a row, so `count_active` continues to report 0.
    #[test]
    fn insert_placeholder_is_noop_after_phase_1_migration() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();

            let mut hash = [0u8; 32];
            for (i, b) in hash.iter_mut().enumerate() {
                *b = i as u8;
            }
            let id = insert_placeholder(&pool, hash, "ignored").await.unwrap();
            // Still returns a UUID v7 for source-compat with Phase 0 callers.
            assert_eq!(id.get_version_num(), 7);
            // No row was written — count_active reports 0.
            assert_eq!(count_active(&pool).await.unwrap(), 0);
        });
    }

    /// The placeholder table itself must be gone after migrations apply.
    /// This is the proof that 20260420020000_backtest_runs.sql ran.
    #[test]
    fn placeholder_table_was_dropped_by_phase_1_migration() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();

            let exists: (i64,) = sqlx::query_as(
                "SELECT COUNT(*) FROM sqlite_master \
                 WHERE type = 'table' AND name = 'placeholder_backtest_runs'",
            )
            .fetch_one(&pool)
            .await
            .unwrap();
            assert_eq!(exists.0, 0, "placeholder_backtest_runs should be dropped");
        });
    }
}
