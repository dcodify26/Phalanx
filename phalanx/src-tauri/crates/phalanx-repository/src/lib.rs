//! sqlx-backed repository: pool init + migration runner + typed
//! settings access. Plan 00-02 Task 2 (FOUND-03).
//!
//! The crate is intentionally thin — it owns the SQLite connection
//! lifecycle and the `app_settings` mutation surface but does NOT host
//! any business logic. Phase 1+ adds tables (backtest_runs, scores,
//! tournament_seasons, etc.) by adding new modules here.
//!
//! ## Pool init contract
//!
//! [`init_database`] is the single function the host calls during
//! startup. It:
//!   1. Builds a `sqlite://<storage_dir>/phalanx.db?mode=rwc` URL.
//!   2. Opens a pool with `SqlitePoolOptions::new().max_connections(8)`.
//!   3. Applies the SQLite init pragmas per RESEARCH §7.1
//!      (WAL + NORMAL synchronous + foreign_keys + busy_timeout).
//!   4. Runs the embedded migrations from `migrations/`.
//!   5. Returns the pool.
//!
//! ## Same-file invariant with tauri-plugin-sql
//!
//! The host wires `tauri-plugin-sql` to point its JS-side Database.load()
//! at the SAME file path this function opens. Both connections share one
//! `libsqlite3-sys` (Pitfall A) — sqlx-sqlite's bundled feature is the
//! only path linking it.

#![forbid(unsafe_code)]

use std::path::Path;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{ConnectOptions, SqlitePool};

pub mod backtest_runs;
pub mod compliance_log;
pub mod migrate;
pub mod optimization_runs;
pub mod placeholder_backtest_runs;
pub mod settings;

// Plan 02-01 pre-declared placeholders for Plans 02-02/03. Each file is
// a single-line stub that Wave 2 OVERWRITES with the real repository
// module. Pre-declared here so Plans 02-02/03 don't have to edit lib.rs
// and can run in parallel without conflicting on this file.
pub mod audit_log;
pub mod scores;
pub mod season_transitions;
pub mod tournament_seasons;

// ── Phase 03 ─────────────────────────────────────────────────────────────────
// Plan 03-01 Task 3 pre-declared placeholders for Phase 3 Wave 2 + Wave 3.
// Plan 03-03 OVERWRITES magic_numbers.rs + ea_files.rs via full Write.
pub mod ea_files;
pub mod magic_numbers;

/// Repository-layer errors. Mapped into `AppError` by the host via
/// the `#[from] sqlx::Error` impl.
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("sqlx error: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("migration error: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid storage path: {0}")]
    InvalidStoragePath(String),
    /// JSON encode/decode failure for the trades_json + equity_points_json
    /// + parameter_sets_json columns introduced in Plan 01-02.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    // ── Phase 03 — magic-number allocator errors (Plan 03-03) ────────────────
    /// All 1M slots in `[8_000_000, 8_999_999]` have been claimed.
    /// Plan 03-04's host-layer mapping routes this to `AppError::MagicExhausted`.
    #[error("magic number namespace exhausted (8_000_000..8_999_999)")]
    MagicNamespaceExhausted,

    /// Every retry attempt found its candidate taken by a concurrent claimer.
    /// Indicates pathological concurrency — should not occur in normal usage.
    #[error("magic number allocation conflict after {attempts} retries")]
    MagicAllocationConflict { attempts: u32 },

    /// `revoke` was called on a magic that does not exist or is already revoked.
    #[error("magic number {magic} not found or already revoked")]
    MagicNotFound { magic: i64 },
}

// ── Phase 03 re-exports ───────────────────────────────────────────────────────
pub use magic_numbers::{MagicAllocator, EXHAUSTION_WARN_THRESHOLD, NAMESPACE_MAX, NAMESPACE_MIN};
pub use ea_files::{EaFileInput, EaFileRow, get_ea_file, insert_ea_file, list_ea_files_for_trader, soft_delete_ea_file, soft_delete_ea_file_by_path};

/// Open the Phalanx SQLite store at `<storage_dir>/phalanx.db`,
/// applying init pragmas + migrations. Idempotent — re-running on an
/// already-migrated DB is a no-op.
///
/// `storage_dir` MUST already pass [`require_safe_storage_dir`] in the
/// host's `services::storage_safety` module — this function does NOT
/// re-check (separation of concerns; the host is the single chokepoint).
pub async fn init_database(storage_dir: &Path) -> Result<SqlitePool, RepositoryError> {
    std::fs::create_dir_all(storage_dir)?;
    let db_file = storage_dir.join("phalanx.db");

    // SqliteConnectOptions builds the pragmas into the connect handshake
    // so they're applied to every connection in the pool. RESEARCH §7.1.
    let mut opts = SqliteConnectOptions::new()
        .filename(&db_file)
        .create_if_missing(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        .synchronous(sqlx::sqlite::SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(std::time::Duration::from_millis(5000));

    // wal_autocheckpoint isn't on the typed builder; set via raw pragma.
    // Apply once per checkout via the pool's after_connect hook.
    opts = opts.pragma("wal_autocheckpoint", "1000");

    // Lower the sqlx::query log noise — every query at INFO is too much.
    opts = opts.log_statements(tracing::log::LevelFilter::Debug);

    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(opts)
        .await?;

    migrate::run(&pool).await?;

    Ok(pool)
}

#[cfg(test)]
mod tests {
    //! Cross-module tests that exercise both pool init AND settings in
    //! one async runtime. Per-module unit tests live in their own files.

    use super::*;
    use phalanx_domain::OnboardingStep;
    use tempfile::TempDir;

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("build tokio rt")
    }

    /// Plan-spec Test 1: init_database runs migration 0001, applies
    /// pragmas, and inserts the singleton app_settings row.
    #[test]
    fn init_database_runs_migration_and_inserts_singleton() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.expect("init db");
            // Singleton row exists.
            let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM app_settings")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(count.0, 1, "app_settings singleton row missing");
            // schema_versions has version 1.
            let v: (i64,) = sqlx::query_as("SELECT version FROM schema_versions WHERE version = 1")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(v.0, 1);
            // WAL pragma applied (returns "wal" when active).
            let mode: (String,) = sqlx::query_as("PRAGMA journal_mode")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(mode.0.to_lowercase(), "wal");
            // foreign_keys enabled.
            let fk: (i64,) = sqlx::query_as("PRAGMA foreign_keys")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(fk.0, 1);
        });
    }

    /// Plan-spec Test 2: a second INSERT INTO app_settings (id) VALUES (1)
    /// fails with a UNIQUE / PK constraint (singleton invariant via
    /// PK + CHECK id=1).
    #[test]
    fn cannot_insert_second_app_settings_row() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();
            let result = sqlx::query("INSERT INTO app_settings (id) VALUES (1)")
                .execute(&pool)
                .await;
            assert!(
                result.is_err(),
                "expected duplicate-PK error, got Ok({result:?})"
            );
            // And id != 1 violates the CHECK constraint.
            let result_check =
                sqlx::query("INSERT INTO app_settings (id) VALUES (2)")
                    .execute(&pool)
                    .await;
            assert!(
                result_check.is_err(),
                "expected CHECK (id = 1) violation, got Ok"
            );
        });
    }

    /// Plan-spec Test 3: set_disclaimer_acknowledged writes both
    /// disclaimer columns; load returns them.
    #[test]
    fn disclaimer_round_trips() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();
            let now = chrono::Utc::now();
            settings::set_disclaimer_acknowledged(&pool, now, 1)
                .await
                .unwrap();
            let s = settings::load(&pool).await.unwrap();
            assert_eq!(s.disclaimer_version, Some(1));
            assert!(s.disclaimer_acknowledged_at.is_some());
        });
    }

    /// Plan-spec Test 4: set_onboarding_step updates the column.
    #[test]
    fn onboarding_step_advances() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();
            // Default after migration is Disclaimer.
            let s0 = settings::load(&pool).await.unwrap();
            assert_eq!(s0.onboarding_step, OnboardingStep::Disclaimer);
            // Advance.
            settings::set_onboarding_step(&pool, OnboardingStep::Mt4Paths)
                .await
                .unwrap();
            let s1 = settings::load(&pool).await.unwrap();
            assert_eq!(s1.onboarding_step, OnboardingStep::Mt4Paths);
        });
    }
}
