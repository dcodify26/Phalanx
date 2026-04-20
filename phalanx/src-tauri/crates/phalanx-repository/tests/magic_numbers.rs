//! Integration tests for `MagicAllocator`.
//!
//! Each test creates an isolated in-memory SQLite pool with all migrations
//! applied.  Pattern per STATE.md (Plan 01-02): `SqlitePoolOptions::new()
//! .max_connections(1).connect("sqlite::memory:")` + `migrate::run`.
//!
//! Tests are grouped by the seven behaviours described in 03-03-PLAN.md.

use phalanx_repository::{
    migrate,
    magic_numbers::{MagicAllocator, EXHAUSTION_WARN_THRESHOLD, NAMESPACE_MAX, NAMESPACE_MIN},
    RepositoryError,
};
use sqlx::sqlite::SqlitePoolOptions;

/// Helper: build an isolated in-memory pool with all migrations applied.
async fn make_pool() -> sqlx::SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("open in-memory DB");
    migrate::run(&pool).await.expect("run migrations");
    pool
}

// ── Test 1 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn claim_returns_fresh_number_in_namespace() {
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    let m1 = alloc
        .claim("trader-1", "donchian-v1", "EA_Alice_donchian.mq4")
        .await
        .expect("first claim");
    let m2 = alloc
        .claim("trader-1", "donchian-v1", "EA_Alice_donchian2.mq4")
        .await
        .expect("second claim");

    assert_eq!(m1, NAMESPACE_MIN, "first claim must be NAMESPACE_MIN");
    assert_eq!(m2, NAMESPACE_MIN + 1, "second claim must be NAMESPACE_MIN + 1");

    // Both rows visible with revoked_at IS NULL.
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM magic_numbers WHERE revoked_at IS NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 2);
}

// ── Test 2 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn claim_skips_externally_reserved_numbers() {
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    // Pre-reserve 8_000_000 and 8_000_002 as externals.
    let reserved = alloc
        .reserve_external(&[NAMESPACE_MIN, NAMESPACE_MIN + 2])
        .await
        .expect("reserve_external");
    assert_eq!(reserved, 2);

    // Claim should skip 8_000_000 → use 8_000_001.
    // Actually MAX(magic)+1 strategy: max is 8_000_002, next = 8_000_003.
    // The reserve inserts 8_000_000 and 8_000_002.
    // MAX = 8_000_002 → next candidate = 8_000_003.
    let m1 = alloc.claim("trader-1", "meth-1", "ea1.mq4").await.expect("claim 1");
    let m2 = alloc.claim("trader-1", "meth-1", "ea2.mq4").await.expect("claim 2");
    let m3 = alloc.claim("trader-1", "meth-1", "ea3.mq4").await.expect("claim 3");

    // None of the claimed values should be the externally reserved ones.
    assert_ne!(m1, NAMESPACE_MIN, "should not return reserved 8_000_000");
    assert_ne!(m1, NAMESPACE_MIN + 2, "should not return reserved 8_000_002");
    assert_ne!(m2, NAMESPACE_MIN, "should not return reserved 8_000_000");
    assert_ne!(m2, NAMESPACE_MIN + 2, "should not return reserved 8_000_002");
    assert_ne!(m3, NAMESPACE_MIN, "should not return reserved 8_000_000");
    assert_ne!(m3, NAMESPACE_MIN + 2, "should not return reserved 8_000_002");

    // All returned values must be in namespace and distinct.
    for &m in &[m1, m2, m3] {
        assert!(
            (NAMESPACE_MIN..=NAMESPACE_MAX).contains(&m),
            "claimed magic {m} out of namespace"
        );
    }
    let mut claimed = vec![m1, m2, m3];
    claimed.sort_unstable();
    claimed.dedup();
    assert_eq!(claimed.len(), 3, "all claimed values must be distinct");
}

// ── Test 3 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn claim_is_race_safe() {
    // Multiple connections so concurrent claims actually contend.
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect("sqlite::memory:?cache=shared")
        .await
        .expect("open in-memory DB");
    migrate::run(&pool).await.expect("run migrations");

    let alloc = std::sync::Arc::new(MagicAllocator::new(pool.clone()));

    // Spawn 10 concurrent claims via tokio tasks.
    let handles: Vec<_> = (0..10)
        .map(|i| {
            let a = alloc.clone();
            tokio::spawn(async move {
                a.claim(
                    &format!("trader-{i}"),
                    "donchian-v1",
                    &format!("ea_{i}.mq4"),
                )
                .await
                .expect("concurrent claim must not fail")
            })
        })
        .collect();

    let mut results = Vec::with_capacity(10);
    for h in handles {
        results.push(h.await.expect("task panicked"));
    }

    // All 10 must be distinct.
    results.sort_unstable();
    results.dedup();
    assert_eq!(results.len(), 10, "concurrent claims must produce distinct magic numbers");

    // All in namespace.
    for &m in &results {
        assert!(
            (NAMESPACE_MIN..=NAMESPACE_MAX).contains(&m),
            "claimed magic {m} out of namespace"
        );
    }
}

// ── Test 4 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn claim_errors_on_namespace_exhaustion() {
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    // Insert a row at NAMESPACE_MAX so the next candidate (MAX+1) is outside.
    sqlx::query(
        "INSERT INTO magic_numbers (magic, trader_id, methodology_id, ea_filename) \
         VALUES (?, 'synthetic', 'synthetic', 'synthetic.mq4')",
    )
    .bind(NAMESPACE_MAX)
    .execute(&pool)
    .await
    .expect("insert at NAMESPACE_MAX");

    let result = alloc.claim("trader-1", "meth-1", "ea.mq4").await;
    assert!(
        matches!(result, Err(RepositoryError::MagicNamespaceExhausted)),
        "expected MagicNamespaceExhausted, got {result:?}"
    );
}

// ── Test 5 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn revoke_marks_revoked_at_without_reuse() {
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    let m1 = alloc.claim("trader-1", "meth-1", "ea1.mq4").await.expect("claim");
    assert_eq!(m1, NAMESPACE_MIN);

    // Revoke it.
    alloc.revoke(m1).await.expect("revoke");

    // Verify revoked_at is set.
    let revoked_at: Option<String> =
        sqlx::query_scalar("SELECT revoked_at FROM magic_numbers WHERE magic = ?")
            .bind(m1)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(revoked_at.is_some(), "revoked_at should be set after revoke");

    // Next claim must NOT return m1 (never-reclaim invariant).
    let m2 = alloc.claim("trader-1", "meth-1", "ea2.mq4").await.expect("second claim");
    assert_ne!(m2, m1, "revoked magic must never be reused");
    assert!(
        (NAMESPACE_MIN..=NAMESPACE_MAX).contains(&m2),
        "second claim out of namespace"
    );
}

// ── Test 6 — exhaustion canary constant ──────────────────────────────────────

#[test]
fn exhaustion_canary_threshold_constant_is_900_000() {
    // Documents the CONTEXT.md requirement: "panic loudly at 90% exhaustion
    // (900k claimed)". The actual dynamic check is in `claim` and
    // `check_exhaustion_canary`; this test is the compile-time audit trail.
    assert_eq!(
        EXHAUSTION_WARN_THRESHOLD,
        900_000,
        "EXHAUSTION_WARN_THRESHOLD must be 900_000 (90% of 1M namespace)"
    );
}

// ── Test 7 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn sqlite_constraint_error_code_on_duplicate_primary_key() {
    let pool = make_pool().await;

    // First insert succeeds.
    sqlx::query(
        "INSERT INTO magic_numbers (magic, trader_id, methodology_id, ea_filename) \
         VALUES (?, 'trader-1', 'meth-1', 'ea.mq4')",
    )
    .bind(NAMESPACE_MIN)
    .execute(&pool)
    .await
    .expect("first insert");

    // Second insert on same PK must fail.
    let result = sqlx::query(
        "INSERT INTO magic_numbers (magic, trader_id, methodology_id, ea_filename) \
         VALUES (?, 'trader-2', 'meth-2', 'ea2.mq4')",
    )
    .bind(NAMESPACE_MIN)
    .execute(&pool)
    .await;

    assert!(result.is_err(), "duplicate PK insert must fail");
    match result.unwrap_err() {
        sqlx::Error::Database(dbe) => {
            let code = dbe.code();
            // Document which error code SQLite actually returns for a PK violation.
            // RESEARCH §Section 5 predicts "2067" (SQLITE_CONSTRAINT_UNIQUE) or
            // "1555" (SQLITE_CONSTRAINT_PRIMARYKEY). Accept either; log which fires.
            let code_str = code.as_deref().unwrap_or("NONE");
            println!("SQLite PK violation code in this environment: {code_str}");
            assert!(
                code_str == "1555" || code_str == "2067",
                "expected SQLite constraint code 1555 or 2067, got {code_str}"
            );
        }
        other => panic!("expected Database error, got: {other:?}"),
    }
}

// ── Test 8 — reserve_external idempotent ─────────────────────────────────────

#[tokio::test]
async fn reserve_external_is_idempotent() {
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    let r1 = alloc
        .reserve_external(&[NAMESPACE_MIN, NAMESPACE_MIN + 1])
        .await
        .expect("first reserve");
    assert_eq!(r1, 2);

    // Second call with same magics is a no-op (INSERT OR IGNORE).
    let r2 = alloc
        .reserve_external(&[NAMESPACE_MIN, NAMESPACE_MIN + 1])
        .await
        .expect("second reserve");
    assert_eq!(r2, 0, "second reserve_external with same magics must insert 0 rows");

    // Still only 2 rows in the table.
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM magic_numbers")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 2);
}

// ── Test 9 — revoke non-existent magic ───────────────────────────────────────

#[tokio::test]
async fn revoke_nonexistent_magic_returns_error() {
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    let result = alloc.revoke(NAMESPACE_MIN).await;
    assert!(
        matches!(result, Err(RepositoryError::MagicNotFound { magic: _ })),
        "expected MagicNotFound, got {result:?}"
    );
}
