//! Typed access to the singleton `app_settings` row. Every mutator
//! UPDATEs `id = 1` — never INSERTs (RESEARCH Pitfall E). Migration
//! 0001 already inserted the row; subsequent code only updates it.

use chrono::{DateTime, Utc};
use phalanx_domain::OnboardingStep;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

use crate::RepositoryError;

/// In-memory snapshot of the singleton `app_settings` row. Every column
/// from migration 0001 is mirrored — Plan 05 onboarding paints into
/// every NULL-able column.
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct AppSettings {
    pub id: i64,
    pub disclaimer_acknowledged_at: Option<DateTime<Utc>>,
    pub disclaimer_version: Option<i64>,
    pub onboarding_step: OnboardingStep,
    pub demo_broker_account_id: Option<String>,
    pub demo_broker_server: Option<String>,
    pub demo_broker_designated_at: Option<DateTime<Utc>>,
    pub mt4_install_root: Option<String>,
    pub mt4_experts_dir: Option<String>,
    pub mt4_tester_files_dir: Option<String>,
    pub mt4_terminal_exe: Option<String>,
    pub mt4_build: Option<i64>,
    pub tickdata_configured: i64,
    pub window_position_x: Option<i64>,
    pub window_position_y: Option<i64>,
    pub window_width: Option<i64>,
    pub window_height: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Load the (always-exactly-one) row. Returns `Err` if the row is
/// missing — that means migration 0001 did not run, which is a
/// critical invariant violation.
pub async fn load(pool: &SqlitePool) -> Result<AppSettings, RepositoryError> {
    let row: AppSettings = sqlx::query_as("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(pool)
        .await?;
    Ok(row)
}

/// Validated MT4 paths shape (host-side `services::mt4_discovery` will
/// produce one of these in Plan 05; we declare the type here so the
/// settings setter can take it as input).
#[derive(Debug, Clone)]
pub struct ValidatedMt4Paths {
    pub install_root: String,
    pub experts_dir: String,
    pub tester_files_dir: String,
    pub terminal_exe: String,
    pub build: i64,
}

/// Record disclaimer acknowledgement (COMPL-01). UPDATE on id = 1.
pub async fn set_disclaimer_acknowledged(
    pool: &SqlitePool,
    at: DateTime<Utc>,
    version: i64,
) -> Result<(), RepositoryError> {
    sqlx::query(
        "UPDATE app_settings
         SET disclaimer_acknowledged_at = ?1,
             disclaimer_version = ?2,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = 1",
    )
    .bind(at)
    .bind(version)
    .execute(pool)
    .await?;
    Ok(())
}

/// Record demo-broker designation (ONBOARD-03). UPDATE on id = 1.
pub async fn set_demo_broker(
    pool: &SqlitePool,
    account_id: &str,
    server: &str,
    at: DateTime<Utc>,
) -> Result<(), RepositoryError> {
    sqlx::query(
        "UPDATE app_settings
         SET demo_broker_account_id = ?1,
             demo_broker_server = ?2,
             demo_broker_designated_at = ?3,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = 1",
    )
    .bind(account_id)
    .bind(server)
    .bind(at)
    .execute(pool)
    .await?;
    Ok(())
}

/// Record validated MT4 paths (ONBOARD-01). UPDATE on id = 1.
pub async fn set_mt4_paths(
    pool: &SqlitePool,
    paths: &ValidatedMt4Paths,
) -> Result<(), RepositoryError> {
    sqlx::query(
        "UPDATE app_settings
         SET mt4_install_root = ?1,
             mt4_experts_dir = ?2,
             mt4_tester_files_dir = ?3,
             mt4_terminal_exe = ?4,
             mt4_build = ?5,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = 1",
    )
    .bind(&paths.install_root)
    .bind(&paths.experts_dir)
    .bind(&paths.tester_files_dir)
    .bind(&paths.terminal_exe)
    .bind(paths.build)
    .execute(pool)
    .await?;
    Ok(())
}

/// Advance the onboarding state machine. UPDATE on id = 1.
pub async fn set_onboarding_step(
    pool: &SqlitePool,
    step: OnboardingStep,
) -> Result<(), RepositoryError> {
    sqlx::query(
        "UPDATE app_settings
         SET onboarding_step = ?1,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
         WHERE id = 1",
    )
    .bind(step.as_sql_str())
    .execute(pool)
    .await?;
    Ok(())
}

/// Convenience reader for just the onboarding step. Plan 05 calls this
/// from `get_onboarding_state` and from the window-state gating in
/// `main.rs::run` (Pitfall F — force 1600x1000 until Complete).
pub async fn get_onboarding_step(pool: &SqlitePool) -> Result<OnboardingStep, RepositoryError> {
    let row: (OnboardingStep,) =
        sqlx::query_as("SELECT onboarding_step FROM app_settings WHERE id = 1")
            .fetch_one(pool)
            .await?;
    Ok(row.0)
}
