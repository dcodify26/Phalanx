//! Magic-number claim-with-purpose allocator.
//!
//! Namespace: `[8_000_000, 8_999_999]` (1 million slots — 27 years at 100
//! EAs/day). Never-reclaim: `revoked_at` is a soft-delete; the allocator never
//! returns a previously-revoked magic number.
//!
//! ## Race-safety
//!
//! `claim` uses `MAX(magic)+1` as the next candidate and inserts with
//! `INSERT INTO … VALUES …` (no OR IGNORE). If a concurrent writer claims the
//! same candidate between our SELECT MAX and our INSERT, SQLite returns a
//! UNIQUE/PK constraint violation. We retry up to `MAX_CLAIM_RETRIES` times.
//!
//! ## Error codes
//!
//! SQLite returns `1555` (`SQLITE_CONSTRAINT_PRIMARYKEY`) for PRIMARY KEY
//! violations and `2067` (`SQLITE_CONSTRAINT_UNIQUE`) for UNIQUE constraint
//! violations. Since our UNIQUE is the PK itself, we accept either code.
//! Test 7 in `tests/magic_numbers.rs` documents which one fires in this
//! environment as the canonical reference.

use sqlx::SqlitePool;

use crate::RepositoryError;

/// Lower bound of the Phalanx magic-number namespace.
pub const NAMESPACE_MIN: i64 = 8_000_000;

/// Upper bound of the Phalanx magic-number namespace.
pub const NAMESPACE_MAX: i64 = 8_999_999;

/// Threshold at which `claim` (and `check_exhaustion_canary`) emit a
/// `tracing::warn!` — 90 % of the 1 M namespace.
///
/// CONTEXT.md §"Magic-number allocator" + Security Engineer mandate:
/// surface namespace pressure loudly before exhaustion causes failures.
pub const EXHAUSTION_WARN_THRESHOLD: i64 = 900_000;

const MAX_CLAIM_RETRIES: u32 = 10;

/// Race-safe magic-number allocator backed by the `magic_numbers` SQLite table.
///
/// Holds a reference to the shared pool; cheap to clone (pool is `Arc`-backed).
#[derive(Debug, Clone)]
pub struct MagicAllocator {
    pool: SqlitePool,
}

impl MagicAllocator {
    /// Create a new allocator wrapping an already-migrated pool.
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Claim the next available magic number in the namespace for an EA.
    ///
    /// Returns the freshly-allocated `i64` magic on success.
    ///
    /// # Errors
    ///
    /// - `MagicNamespaceExhausted` — no free slot in `[NAMESPACE_MIN, NAMESPACE_MAX]`.
    /// - `MagicAllocationConflict` — 10 concurrent retries all collided (extremely
    ///   unlikely under normal usage; indicates a workload that needs batching).
    /// - `Sqlx(_)` — any other database error.
    pub async fn claim(
        &self,
        trader_id: &str,
        methodology_id: &str,
        ea_filename: &str,
    ) -> Result<i64, RepositoryError> {
        let mut attempts: u32 = 0;

        loop {
            // Determine the next candidate: MAX(magic)+1 within namespace.
            // If no rows yet, start at NAMESPACE_MIN.
            let current_max: Option<i64> = sqlx::query_scalar(
                "SELECT MAX(magic) FROM magic_numbers \
                 WHERE magic BETWEEN ? AND ?",
            )
            .bind(NAMESPACE_MIN)
            .bind(NAMESPACE_MAX)
            .fetch_one(&self.pool)
            .await?;

            let candidate = match current_max {
                Some(m) => m + 1,
                None => NAMESPACE_MIN,
            };

            if candidate > NAMESPACE_MAX {
                return Err(RepositoryError::MagicNamespaceExhausted);
            }

            // ── Exhaustion canary ─────────────────────────────────────────
            // Count active (non-revoked) claims. Fire a warn when >= 90 %.
            // CONTEXT.md + Security Engineer: loud canary before failures,
            // not after.  Also fired by `check_exhaustion_canary()` on startup.
            let claimed_active: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM magic_numbers \
                 WHERE magic BETWEEN ? AND ? AND revoked_at IS NULL",
            )
            .bind(NAMESPACE_MIN)
            .bind(NAMESPACE_MAX)
            .fetch_one(&self.pool)
            .await?;

            if claimed_active >= EXHAUSTION_WARN_THRESHOLD {
                tracing::warn!(
                    claimed_active,
                    threshold = EXHAUSTION_WARN_THRESHOLD,
                    "magic number namespace at >=90% exhaustion — investigate EA leak"
                );
            }

            // ── Race-safe INSERT ──────────────────────────────────────────
            // No OR IGNORE / OR REPLACE — a collision = concurrent claimer
            // took our candidate.  Retry with the new MAX.
            let result = sqlx::query(
                "INSERT INTO magic_numbers (magic, trader_id, methodology_id, ea_filename) \
                 VALUES (?, ?, ?, ?)",
            )
            .bind(candidate)
            .bind(trader_id)
            .bind(methodology_id)
            .bind(ea_filename)
            .execute(&self.pool)
            .await;

            match result {
                Ok(_) => return Ok(candidate),

                // SQLITE_CONSTRAINT_PRIMARYKEY = 1555
                // SQLITE_CONSTRAINT_UNIQUE     = 2067
                // Accept both: PK is a UNIQUE constraint in SQLite's eyes,
                // but which code fires depends on the SQLite version.
                Err(sqlx::Error::Database(ref dbe))
                    if dbe.code().as_deref() == Some("1555")
                        || dbe.code().as_deref() == Some("2067") =>
                {
                    attempts += 1;
                    if attempts > MAX_CLAIM_RETRIES {
                        return Err(RepositoryError::MagicAllocationConflict { attempts });
                    }
                    // Yield to let the concurrent claimer finish, then re-read MAX.
                    tokio::task::yield_now().await;
                }

                Err(e) => return Err(RepositoryError::Sqlx(e)),
            }
        }
    }

    /// Bulk-insert externally-discovered magics (pre-scan of MT4/Experts/).
    ///
    /// Uses `INSERT OR IGNORE` — safe to call multiple times; subsequent calls
    /// with already-reserved magics are no-ops. Out-of-namespace values are
    /// silently skipped (user-authored EAs may use any magic range).
    ///
    /// Returns the count of rows actually inserted.
    pub async fn reserve_external(&self, magics: &[i64]) -> Result<usize, RepositoryError> {
        let mut inserted = 0usize;

        for &magic in magics {
            // Skip values outside our namespace — we don't own them.
            if !(NAMESPACE_MIN..=NAMESPACE_MAX).contains(&magic) {
                continue;
            }

            let r = sqlx::query(
                "INSERT OR IGNORE INTO magic_numbers \
                   (magic, trader_id, methodology_id, ea_filename) \
                 VALUES (?, 'external', 'external', 'external')",
            )
            .bind(magic)
            .execute(&self.pool)
            .await?;

            if r.rows_affected() > 0 {
                inserted += 1;
            }
        }

        Ok(inserted)
    }

    /// Mark a previously-claimed magic as revoked.
    ///
    /// Sets `revoked_at` to the current UTC timestamp. The row is NEVER deleted
    /// and the magic is NEVER reallocated (soft-delete, never-reclaim per
    /// CONTEXT.md). If the magic is not found or already revoked, returns
    /// `MagicNotFound`.
    pub async fn revoke(&self, magic: i64) -> Result<(), RepositoryError> {
        let r = sqlx::query(
            "UPDATE magic_numbers \
             SET revoked_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') \
             WHERE magic = ? AND revoked_at IS NULL",
        )
        .bind(magic)
        .execute(&self.pool)
        .await?;

        if r.rows_affected() == 0 {
            return Err(RepositoryError::MagicNotFound { magic });
        }

        Ok(())
    }

    /// Standalone exhaustion check for startup bringup / Settings UI button.
    ///
    /// Also fires on every `claim` call. This separate method is exposed so
    /// Plan 03-04's startup sequence and future Settings "scan now" can
    /// surface the warning without allocating.
    pub async fn check_exhaustion_canary(&self) -> Result<(), RepositoryError> {
        let claimed: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM magic_numbers \
             WHERE magic BETWEEN ? AND ? AND revoked_at IS NULL",
        )
        .bind(NAMESPACE_MIN)
        .bind(NAMESPACE_MAX)
        .fetch_one(&self.pool)
        .await?;

        if claimed >= EXHAUSTION_WARN_THRESHOLD {
            tracing::warn!(
                claimed,
                threshold = EXHAUSTION_WARN_THRESHOLD,
                "magic number namespace at >=90% exhaustion — investigate EA leak"
            );
        }

        Ok(())
    }
}
