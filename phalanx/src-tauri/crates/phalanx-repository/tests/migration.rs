//! Integration tests for the migration runner against real SQLite files.
//!
//! These tests live OUTSIDE the crate's `src/` so they exercise the
//! public API exactly the way the host binary does (init_database +
//! settings::*). The colocated `#[cfg(test)] mod tests` in `lib.rs`
//! covers the same surface; this file makes the test count visible at
//! the workspace level (`cargo nextest run -p phalanx-repository`).

use phalanx_domain::OnboardingStep;
use phalanx_repository::{init_database, settings};
use tempfile::TempDir;

#[tokio::test]
async fn migration_creates_singleton_app_settings() {
    let dir = TempDir::new().unwrap();
    let pool = init_database(dir.path()).await.expect("init db");

    let s = settings::load(&pool).await.expect("load settings");
    assert_eq!(s.id, 1);
    assert_eq!(s.onboarding_step, OnboardingStep::Disclaimer);
    assert!(s.disclaimer_acknowledged_at.is_none());
    assert_eq!(s.tickdata_configured, 0);
}

#[tokio::test]
async fn migration_idempotent() {
    let dir = TempDir::new().unwrap();
    // Run init twice on the same dir; second call must succeed.
    let pool1 = init_database(dir.path()).await.expect("first init");
    drop(pool1);
    let pool2 = init_database(dir.path()).await.expect("second init");
    let s = settings::load(&pool2).await.expect("load");
    assert_eq!(s.id, 1, "data persisted across re-init");
}

#[tokio::test]
async fn compliance_log_table_exists() {
    let dir = TempDir::new().unwrap();
    let pool = init_database(dir.path()).await.unwrap();
    // Insert + read back a row to prove the table + index exist.
    sqlx::query("INSERT INTO compliance_log (id, event_type, payload) VALUES (?1, ?2, ?3)")
        .bind("019617c8-0000-7000-8000-000000000001")
        .bind("disclaimer_ack")
        .bind(r#"{"version":1}"#)
        .execute(&pool)
        .await
        .expect("insert compliance row");
    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM compliance_log WHERE event_type = 'disclaimer_ack'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count.0, 1);
}

#[tokio::test]
async fn pragmas_applied() {
    let dir = TempDir::new().unwrap();
    let pool = init_database(dir.path()).await.unwrap();
    let mode: (String,) = sqlx::query_as("PRAGMA journal_mode")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(mode.0.to_lowercase(), "wal");

    let sync: (i64,) = sqlx::query_as("PRAGMA synchronous")
        .fetch_one(&pool)
        .await
        .unwrap();
    // NORMAL = 1
    assert_eq!(sync.0, 1);
}
