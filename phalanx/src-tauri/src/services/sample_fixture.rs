//! Bundled sample-fixture importer (Plan 05 / RESEARCH §4.7 / ONBOARD-05).
//!
//! Phase 0 ships ONE bundled `.htm` fixture so the user lands in a
//! populated Lab placeholder seconds after onboarding finishes. The
//! file is bundled via `tauri.conf.json bundle.resources` and resolved
//! at runtime via `BaseDirectory::Resource` (Pitfall G — never construct
//! resource paths by string).
//!
//! Phase 0 does NOT parse the .htm — the real MT4 parser lands in
//! Phase 1 INGEST. We only:
//!   1. Read the bundled bytes.
//!   2. SHA-256 hash them so re-imports are dedupable.
//!   3. Write one row to the Phase-0-temporary
//!      `placeholder_backtest_runs` table.
//!
//! **Plan 01-02 update:** the placeholder table is dropped by migration
//! `20260420020000_backtest_runs.sql`. The call to `insert_placeholder`
//! below now no-ops (returns Ok without writing). The bundled-file read
//! and SHA-256 hash still execute exactly as before so the onboarding UX
//! is unchanged in Phase 0 mode. Plan 01-03 will replace this entire
//! function with the real `services::ingest::run` pipeline that calls
//! `phalanx_mt4_parser::parse_report` then writes to `backtest_runs`.

use sha2::{Digest, Sha256};
use tauri::path::BaseDirectory;
use tauri::AppHandle;
use tauri::Manager;

use crate::app_state::AppState;
use crate::error::AppError;

/// The bundled fixture's relative path inside the Tauri resource bundle.
///
/// Documented in `phalanx/src-tauri/src/tauri.conf.json bundle.resources`
/// — Plan 05 added `../../sample-fixtures/icmarkets-xauusd-2024-12.htm`
/// to that list.
pub const SAMPLE_FIXTURE_RESOURCE: &str = "sample-fixtures/icmarkets-xauusd-2024-12.htm";

/// Plan-05 placeholder label for the imported sample row. Phase 1
/// INGEST will replace this with a parsed-broker + parsed-symbol label.
pub const SAMPLE_FIXTURE_LABEL: &str =
    "Sample fixture (Phase 0 placeholder — IC Markets XAUUSD 2024-12)";

/// Resolve, read, hash, and import the bundled sample fixture.
///
/// Returns the SHA-256 digest of the bundle bytes (Phase 1 INGEST will
/// reuse this as the dedup key when migrating placeholder rows into
/// `backtest_runs`).
pub async fn import_bundled(
    app: &AppHandle,
    state: &AppState,
) -> Result<[u8; 32], AppError> {
    let fixture_path = app
        .path()
        .resolve(SAMPLE_FIXTURE_RESOURCE, BaseDirectory::Resource)?;

    let bytes = tokio::fs::read(&fixture_path).await.map_err(|e| {
        AppError::Other(format!(
            "failed to read bundled sample fixture at {}: {e}",
            fixture_path.display()
        ))
    })?;

    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let digest: [u8; 32] = hasher.finalize().into();

    // Plan 01-02: insert_placeholder is now a no-op (table dropped). Plan
    // 01-03 replaces this whole function with the real ingest pipeline.
    #[allow(deprecated)]
    phalanx_repository::placeholder_backtest_runs::insert_placeholder(
        &state.db,
        digest,
        SAMPLE_FIXTURE_LABEL,
    )
    .await
    .map_err(|e| match e {
        phalanx_repository::RepositoryError::Sqlx(s) => AppError::Db(s),
        phalanx_repository::RepositoryError::Migrate(m) => AppError::Migrate(m),
        phalanx_repository::RepositoryError::Io(io) => AppError::Io(io),
        phalanx_repository::RepositoryError::InvalidStoragePath(s) => AppError::Other(s),
        phalanx_repository::RepositoryError::Json(e) => {
            AppError::Other(format!("repository json error: {e}"))
        }
        // Plan 03-03 new variants — unlikely during fixture import but exhaustive match.
        phalanx_repository::RepositoryError::MagicNamespaceExhausted => AppError::MagicExhausted,
        phalanx_repository::RepositoryError::MagicAllocationConflict { attempts } => {
            AppError::Other(format!("magic allocation conflict after {attempts} retries"))
        }
        phalanx_repository::RepositoryError::MagicNotFound { magic } => {
            AppError::Other(format!("magic number {magic} not found or revoked"))
        }
    })?;

    tracing::info!(
        fixture = %fixture_path.display(),
        bytes = bytes.len(),
        "sample fixture imported (Phase 0 placeholder)",
    );
    Ok(digest)
}
