//! **Phase-0-temporary** placeholder for the real backtest_runs table.
//!
//! Plan 05's onboarding wizard ships a one-click sample-fixture import
//! so the user lands in a populated Lab placeholder immediately. The
//! real MT4 .htm parser doesn't exist yet (Phase 1 INGEST), so we
//! synthesize a single audit row keyed by the SHA-256 hash of the
//! bundled .htm bytes. Phase 1 INGEST replaces the hardcoded write
//! with the real parser AND ships a forward-only migration that
//! drops this table after copying any rows of interest into the
//! real `backtest_runs` table (whose schema lives as a comment in
//! `migrations/20260420000000_init.sql`).
//!
//! Migrations are forward-only — this file MUST stay in the repo
//! after Phase 1 ships so a fresh installer can replay every
//! migration in order.

use sqlx::SqlitePool;
use uuid::Uuid;

use crate::RepositoryError;

/// One placeholder row per sample fixture import. The `source_hash` is
/// the SHA-256 of the bundled `.htm` bytes so re-imports of the same
/// fixture are cheap to dedup downstream.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PlaceholderBacktestRun {
    pub id: String,
    pub source_hash: String,
    pub label: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

/// Insert a single placeholder row. Returns the newly-minted UUID v7.
///
/// `source_hash` is the raw 32-byte SHA-256 digest; we hex-encode
/// (lowercase) for storage so SQLite text comparisons work cleanly.
pub async fn insert_placeholder(
    pool: &SqlitePool,
    source_hash: [u8; 32],
    label: &str,
) -> Result<Uuid, RepositoryError> {
    let id = Uuid::now_v7();
    let hex = hex_lower(&source_hash);
    sqlx::query(
        "INSERT INTO placeholder_backtest_runs (id, source_hash, label) VALUES (?1, ?2, ?3)",
    )
    .bind(id.to_string())
    .bind(hex)
    .bind(label)
    .execute(pool)
    .await?;
    Ok(id)
}

/// Count non-deleted placeholder rows. The frontend MainAppShell uses
/// this to render "{N} sample backtest(s) imported" so the user sees
/// the populated Lab placeholder immediately after onboarding.
pub async fn count_active(pool: &SqlitePool) -> Result<i64, RepositoryError> {
    let row: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM placeholder_backtest_runs WHERE deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

/// Lowercase-hex encode without pulling a `hex` crate dep. 32 bytes →
/// 64 chars; tested below.
fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::init_database;
    use tempfile::TempDir;

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    #[test]
    fn hex_lower_round_trip() {
        let bytes: [u8; 4] = [0x00, 0x0f, 0xa1, 0xff];
        assert_eq!(hex_lower(&bytes), "000fa1ff");
    }

    #[test]
    fn insert_placeholder_writes_one_row() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();

            let mut hash = [0u8; 32];
            for (i, b) in hash.iter_mut().enumerate() {
                *b = i as u8;
            }
            let id = insert_placeholder(&pool, hash, "Sample fixture (Phase 0 placeholder)")
                .await
                .expect("insert");
            assert_eq!(id.get_version_num(), 7);
            assert_eq!(count_active(&pool).await.unwrap(), 1);
        });
    }
}
