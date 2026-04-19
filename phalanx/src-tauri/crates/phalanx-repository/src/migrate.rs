//! Thin wrapper around `sqlx::migrate!` so tests can re-run migrations
//! against fresh in-memory pools without taking a hard dep on the
//! macro's host-relative `migrations/` lookup.
//!
//! The migrations directory lives at `phalanx/src-tauri/migrations/` —
//! relative to THIS crate's manifest dir, that's `../../migrations`.
//! `sqlx::migrate!()` resolves the path at compile time relative to
//! `CARGO_MANIFEST_DIR` of the calling crate, so the literal path here
//! is correct regardless of which workspace member calls it.

use sqlx::SqlitePool;

use crate::RepositoryError;

/// Embedded migrator — pulls every `*.sql` file under
/// `phalanx/src-tauri/migrations/` at compile time into the binary.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

/// Apply every outstanding migration to `pool`. No-op if all are applied.
pub async fn run(pool: &SqlitePool) -> Result<(), RepositoryError> {
    MIGRATOR.run(pool).await?;
    Ok(())
}
