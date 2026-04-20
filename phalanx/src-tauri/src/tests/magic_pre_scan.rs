//! Integration tests for `services::magic_pre_scan`.
//!
//! Tests live here (host crate's integration tests dir) per STATE.md Plan
//! 00-04 placement lock: "Tests live at src-tauri/src/tests/... NOT
//! src-tauri/tests/".
//!
//! Each test creates an isolated `TempDir` MT4/Experts/ tree and an
//! in-memory `SqlitePool` with all migrations applied.

use std::path::Path;

use phalanx_app_lib::services::magic_pre_scan::{
    pre_scan_external_magics, MAX_FILE_BYTES, PER_FILE_TIMEOUT_MS,
};
use phalanx_repository::{magic_numbers::MagicAllocator, migrate};
use sqlx::sqlite::SqlitePoolOptions;
use tempfile::TempDir;
use tokio::fs;

async fn make_pool() -> sqlx::SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("open in-memory DB");
    migrate::run(&pool).await.expect("run migrations");
    pool
}

/// Write a .mq4 file with the given content into a temp directory.
async fn write_mq4(dir: &Path, name: &str, content: &str) -> std::path::PathBuf {
    let path = dir.join(name);
    fs::write(&path, content).await.expect("write .mq4 fixture");
    path
}

// ── Test 1 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn scan_extracts_magic_from_valid_mq4() {
    let tmp = TempDir::new().unwrap();
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    write_mq4(
        tmp.path(),
        "ea.mq4",
        "// Phalanx generated EA\ninput int Magic_Number = 8000042;\n",
    )
    .await;

    let report = pre_scan_external_magics(tmp.path(), &alloc)
        .await
        .expect("scan should succeed");

    assert_eq!(report.files_scanned, 1, "one file scanned");
    assert!(
        report.magics_found.contains(&8_000_042),
        "magic 8000042 must be found"
    );
    assert_eq!(report.magics_reserved, 1, "one magic reserved");

    // Verify it's in the DB with trader_id='external'.
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM magic_numbers WHERE magic = ? AND trader_id = 'external'",
    )
    .bind(8_000_042_i64)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 1, "magic 8000042 should be in magic_numbers as external");
}

// ── Test 2 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn scan_handles_multiple_magics_per_file() {
    let tmp = TempDir::new().unwrap();
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    write_mq4(
        tmp.path(),
        "combo.mq4",
        "int magic = 8000100;\nint Magic = 8000200;\n// another magic=8000300\n",
    )
    .await;

    let report = pre_scan_external_magics(tmp.path(), &alloc)
        .await
        .expect("scan");

    assert_eq!(report.files_scanned, 1);
    // All three magics should be found.
    for m in &[8_000_100_i64, 8_000_200, 8_000_300] {
        assert!(
            report.magics_found.contains(m),
            "magic {m} must be in magics_found"
        );
    }
    assert_eq!(report.magics_reserved, 3);
}

// ── Test 3 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn scan_skips_files_over_2mb() {
    let tmp = TempDir::new().unwrap();
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    // Create a file that exceeds MAX_FILE_BYTES.
    // Put the magic line first so it WOULD be captured if the file were read.
    let path = tmp.path().join("big.mq4");
    let oversized: usize = MAX_FILE_BYTES as usize + 1;
    let mut content = b"int magic = 8000099;\n".to_vec();
    content.extend(vec![b' '; oversized]);
    std::fs::write(&path, &content).unwrap();

    let report = pre_scan_external_magics(tmp.path(), &alloc)
        .await
        .expect("scan must not panic on oversized file");

    assert_eq!(
        report.files_skipped_too_large, 1,
        "oversized file must be counted as skipped_too_large"
    );
    assert!(
        !report.magics_found.contains(&8_000_099),
        "magic 8000099 must NOT be captured from oversized file"
    );
    assert_eq!(report.magics_reserved, 0);
}

// ── Test 4 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn scan_tolerates_malformed_utf8() {
    let tmp = TempDir::new().unwrap();
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    // Write a file with invalid UTF-8 bytes.
    let path_bad = tmp.path().join("bad.mq4");
    std::fs::write(&path_bad, b"\xFF\xFE invalid utf-8 content").unwrap();

    // Write a valid companion file.
    write_mq4(tmp.path(), "good.mq4", "int magic = 8000777;\n").await;

    let report = pre_scan_external_magics(tmp.path(), &alloc)
        .await
        .expect("scan must not panic on malformed UTF-8");

    assert_eq!(report.files_skipped_malformed, 1, "bad.mq4 must be skipped");
    assert_eq!(report.files_scanned, 1, "good.mq4 must still be scanned");
    assert!(
        report.magics_found.contains(&8_000_777),
        "magic from good.mq4 must be captured"
    );
}

// ── Test 5 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn scan_handles_empty_and_no_mq4_dirs() {
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    // Empty directory.
    let empty_dir = TempDir::new().unwrap();
    let report = pre_scan_external_magics(empty_dir.path(), &alloc)
        .await
        .expect("scan of empty dir");
    assert_eq!(report.files_scanned, 0);
    assert_eq!(report.magics_reserved, 0);

    // Directory with only .txt files.
    let txt_dir = TempDir::new().unwrap();
    fs::write(txt_dir.path().join("notes.txt"), "magic=8000001")
        .await
        .unwrap();
    let report2 = pre_scan_external_magics(txt_dir.path(), &alloc)
        .await
        .expect("scan of non-.mq4 dir");
    assert_eq!(report2.files_scanned, 0, ".txt files must be ignored");
    assert_eq!(report2.magics_reserved, 0);
}

// ── Test 6 ───────────────────────────────────────────────────────────────────

#[tokio::test]
async fn scan_ignores_out_of_namespace_magics() {
    let tmp = TempDir::new().unwrap();
    let pool = make_pool().await;
    let alloc = MagicAllocator::new(pool.clone());

    write_mq4(tmp.path(), "external.mq4", "int magic = 12345;\n").await;

    let report = pre_scan_external_magics(tmp.path(), &alloc)
        .await
        .expect("scan");

    assert_eq!(report.files_scanned, 1, "file must be scanned");
    assert!(
        report.magics_found.contains(&12_345),
        "12345 found in magics_found (before range filter)"
    );
    // reserve_external silently drops out-of-range values.
    assert_eq!(
        report.magics_reserved, 0,
        "out-of-namespace magic must not be reserved"
    );

    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM magic_numbers WHERE magic = 12345")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 0, "12345 must not appear in magic_numbers");
}

// ── Test 7 — per-file timeout constant ───────────────────────────────────────

#[test]
fn per_file_timeout_constant_is_500ms() {
    // Documents CONTEXT.md requirement: 500ms wall-clock timeout per file.
    // The actual timeout is enforced by `tokio::time::timeout(Duration::from_millis(
    // PER_FILE_TIMEOUT_MS), ...)` in `pre_scan_external_magics`.
    assert_eq!(
        PER_FILE_TIMEOUT_MS, 500,
        "PER_FILE_TIMEOUT_MS must be 500 (per CONTEXT.md Security-Engineer mandate)"
    );
}

// ── Test 8 — max_file_bytes constant ─────────────────────────────────────────

#[test]
fn max_file_bytes_constant_is_2mib() {
    assert_eq!(
        MAX_FILE_BYTES,
        2 * 1024 * 1024,
        "MAX_FILE_BYTES must be 2 MiB (per CONTEXT.md Security-Engineer mandate)"
    );
}
