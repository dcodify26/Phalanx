//! Integration tests for the `ea_files` repository module.
//!
//! Pattern per STATE.md (Plan 01-02): in-memory SQLite pool + migrate::run.
//! Each test is fully isolated.

use phalanx_repository::{
    ea_files::{EaFileInput, get_ea_file, insert_ea_file, list_ea_files_for_trader, soft_delete_ea_file},
    magic_numbers::MagicAllocator,
    migrate,
};
use sqlx::sqlite::SqlitePoolOptions;

async fn make_pool() -> sqlx::SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("open in-memory DB");
    migrate::run(&pool).await.expect("run migrations");
    pool
}

/// Helper: allocate a magic number so FK constraints on ea_files are satisfied.
async fn alloc_magic(pool: &sqlx::SqlitePool) -> i64 {
    let alloc = MagicAllocator::new(pool.clone());
    alloc
        .claim("test-trader", "test-meth", "test-ea.mq4")
        .await
        .expect("alloc magic for test")
}

// ── Test 1 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn insert_ea_file_round_trips() {
    let pool = make_pool().await;
    let magic = alloc_magic(&pool).await;

    let id = uuid::Uuid::now_v7().to_string();
    let input = EaFileInput {
        id: &id,
        magic_number: magic,
        trader_id: "trader-alice",
        methodology_id: "donchian-v1",
        ea_filename: "EA_Alice_donchian.mq4",
        write_path: "C:/MT4/experts/EA_Alice_donchian.mq4",
        write_size_bytes: 12345,
        generator_version: "0.1.0",
    };

    insert_ea_file(&pool, &input).await.expect("insert");

    let row = get_ea_file(&pool, &id).await.expect("get").expect("row exists");
    assert_eq!(row.id, id);
    assert_eq!(row.magic_number, magic);
    assert_eq!(row.trader_id, "trader-alice");
    assert_eq!(row.methodology_id, "donchian-v1");
    assert_eq!(row.ea_filename, "EA_Alice_donchian.mq4");
    assert_eq!(row.write_path, "C:/MT4/experts/EA_Alice_donchian.mq4");
    assert_eq!(row.write_size_bytes, 12345);
    assert_eq!(row.generator_version, "0.1.0");
    assert!(row.deleted_at.is_none());
}

// ── Test 2 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn insert_requires_existing_magic() {
    let pool = make_pool().await;

    // Use a magic number that was never inserted into magic_numbers.
    let id = uuid::Uuid::now_v7().to_string();
    let input = EaFileInput {
        id: &id,
        magic_number: 8_000_042, // Not pre-inserted in magic_numbers.
        trader_id: "trader-1",
        methodology_id: "meth-1",
        ea_filename: "ea.mq4",
        write_path: "C:/MT4/experts/ea.mq4",
        write_size_bytes: 100,
        generator_version: "0.1.0",
    };

    let result = insert_ea_file(&pool, &input).await;
    assert!(
        result.is_err(),
        "inserting ea_file with non-existent magic_number must fail (FK violation)"
    );
}

// ── Test 3 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn unique_write_path_prevents_duplicate_undeleted_rows() {
    let pool = make_pool().await;

    // Allocate two magic numbers for two distinct EA files pointing at the same path.
    let alloc = MagicAllocator::new(pool.clone());
    let magic1 = alloc.claim("trader-1", "meth-1", "ea.mq4").await.unwrap();
    let magic2 = alloc.claim("trader-1", "meth-1", "ea.mq4").await.unwrap();

    let id1 = uuid::Uuid::now_v7().to_string();
    let id2 = uuid::Uuid::now_v7().to_string();
    let shared_path = "C:/MT4/experts/EA_Alice.mq4";

    // First insert succeeds.
    insert_ea_file(
        &pool,
        &EaFileInput {
            id: &id1,
            magic_number: magic1,
            trader_id: "trader-1",
            methodology_id: "meth-1",
            ea_filename: "EA_Alice.mq4",
            write_path: shared_path,
            write_size_bytes: 100,
            generator_version: "0.1.0",
        },
    )
    .await
    .expect("first insert");

    // Second insert to the same write_path while first is not deleted: UNIQUE violation.
    let result = insert_ea_file(
        &pool,
        &EaFileInput {
            id: &id2,
            magic_number: magic2,
            trader_id: "trader-1",
            methodology_id: "meth-1",
            ea_filename: "EA_Alice.mq4",
            write_path: shared_path,
            write_size_bytes: 200,
            generator_version: "0.1.0",
        },
    )
    .await;
    assert!(
        result.is_err(),
        "duplicate write_path on active (non-deleted) row must fail"
    );

    // Soft-delete the first row, then the second insert must succeed.
    soft_delete_ea_file(&pool, &id1).await.expect("soft delete");

    insert_ea_file(
        &pool,
        &EaFileInput {
            id: &id2,
            magic_number: magic2,
            trader_id: "trader-1",
            methodology_id: "meth-1",
            ea_filename: "EA_Alice.mq4",
            write_path: shared_path,
            write_size_bytes: 200,
            generator_version: "0.1.0",
        },
    )
    .await
    .expect("insert after soft-delete of previous row");
}

// ── Test 4 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn list_ea_files_filters_deleted() {
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    let magic_a = alloc.claim("trader-alice", "meth-1", "ea_a.mq4").await.unwrap();
    let magic_b = alloc.claim("trader-alice", "meth-1", "ea_b.mq4").await.unwrap();
    let magic_c = alloc.claim("trader-alice", "meth-1", "ea_c.mq4").await.unwrap();

    let id_a = uuid::Uuid::now_v7().to_string();
    let id_b = uuid::Uuid::now_v7().to_string();
    let id_c = uuid::Uuid::now_v7().to_string();

    for (id, magic, path) in [
        (id_a.as_str(), magic_a, "C:/MT4/EA_a.mq4"),
        (id_b.as_str(), magic_b, "C:/MT4/EA_b.mq4"),
        (id_c.as_str(), magic_c, "C:/MT4/EA_c.mq4"),
    ] {
        insert_ea_file(
            &pool,
            &EaFileInput {
                id,
                magic_number: magic,
                trader_id: "trader-alice",
                methodology_id: "meth-1",
                ea_filename: "ea.mq4",
                write_path: path,
                write_size_bytes: 100,
                generator_version: "0.1.0",
            },
        )
        .await
        .unwrap();
    }

    // Soft-delete row C.
    soft_delete_ea_file(&pool, &id_c).await.unwrap();

    // list with include_deleted=false: returns 2 rows.
    let active = list_ea_files_for_trader(&pool, "trader-alice", false)
        .await
        .expect("list active");
    assert_eq!(active.len(), 2, "expected 2 active rows, got {}", active.len());

    // list with include_deleted=true: returns 3 rows.
    let all = list_ea_files_for_trader(&pool, "trader-alice", true)
        .await
        .expect("list all");
    assert_eq!(all.len(), 3, "expected 3 total rows, got {}", all.len());

    // Verify the deleted row has deleted_at set.
    let deleted_row = all.iter().find(|r| r.id == id_c).expect("row C present");
    assert!(deleted_row.deleted_at.is_some(), "row C must have deleted_at set");
}
