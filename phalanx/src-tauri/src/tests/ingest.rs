//! Plan 01-03 — services::ingest integration tests.
//!
//! Exercises the full parse-then-persist pipeline against an in-memory
//! SQLite pool by calling `services::ingest::run_inner` directly with a
//! no-op emit closure. Constructing a real Tauri `AppHandle` for the
//! event-emitting public `run` is more ceremony than payoff inside
//! cargo-nextest; the orchestration logic lives in `run_inner` and the
//! emit pass-through in `run` is single-line.
//!
//! Coverage matrix per the plan's must-haves:
//!   1. ic-markets fixture round-trips into `backtest_runs` (Stored::Single)
//!   2. duplicate hash short-circuits to `AlreadyImported` without a
//!      second insert (count stays at 1)
//!   3. non-existent path → `AppError::Io`
//!   4. .pdf extension → `AppError::Other` with actionable message
//!   5. alpari optimisation fixture lands in `optimization_runs`
//!   6. mismatched-trade-count synthetic fixture → `AppError::Parser`
//!      (TradeCountMismatch variant)
//!   7. progress events fire in the expected stage order

use std::path::{Path, PathBuf};

use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{migrate::Migrator, SqlitePool};
use tempfile::TempDir;

use phalanx_app_lib::error::AppError;
use phalanx_app_lib::services::ingest::{
    run_inner, IngestOutcome, IngestProgress, StoredKind,
};

// ─── Fixture helpers ────────────────────────────────────────────────

fn parser_fixture_path(name: &str) -> PathBuf {
    // The .htm fixtures live with the parser crate. We point at them
    // by relative path from the host crate's manifest dir (cargo sets
    // CARGO_MANIFEST_DIR to <repo>/phalanx/src-tauri/src/).
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("crates")
        .join("phalanx-mt4-parser")
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// Bring up an in-memory SQLite pool with the host's full migration
/// stack applied. Single connection is critical for `sqlite::memory:`
/// — multiple connections each open their own private in-memory DB.
async fn in_memory_pool() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("sqlite memory pool");
    let migrations_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("migrations");
    let migrator = Migrator::new(migrations_dir.as_path())
        .await
        .expect("migrator new");
    migrator.run(&pool).await.expect("migrate run");
    pool
}

/// Drop-in collector that captures every emitted progress event so tests
/// can assert on the stage sequence. Wrap with `as &mut dyn FnMut(...)`
/// at the call site.
struct Collector(pub Vec<IngestProgress>);
impl Collector {
    fn new() -> Self {
        Self(Vec::new())
    }
}

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

// ─── Tests ──────────────────────────────────────────────────────────

#[test]
fn ingest_ic_markets_fixture_succeeds_into_backtest_runs() {
    rt().block_on(async {
        let pool = in_memory_pool().await;
        let path = parser_fixture_path("icmarkets-xauusd-2024-12.htm");
        assert!(path.is_file(), "fixture not found: {}", path.display());

        let mut collected = Collector::new();
        let outcome = run_inner(&pool, &path, &mut |p| collected.0.push(p))
            .await
            .expect("ingest succeeds");

        match outcome {
            IngestOutcome::Stored { id, kind } => {
                assert!(!id.is_empty(), "id should be set");
                assert_eq!(kind, StoredKind::Single);
            }
            other => panic!("expected Stored::Single, got {other:?}"),
        }

        // Exactly one row landed in backtest_runs.
        let count = phalanx_repository::backtest_runs::count(&pool)
            .await
            .expect("count");
        assert_eq!(count, 1, "exactly one row in backtest_runs");

        // Progress events fired in the expected order.
        let stages: Vec<&'static str> = collected
            .0
            .iter()
            .map(|p| match p {
                IngestProgress::Reading { .. } => "reading",
                IngestProgress::Hashing { .. } => "hashing",
                IngestProgress::Parsing { .. } => "parsing",
                IngestProgress::Persisting { .. } => "persisting",
                IngestProgress::Done { .. } => "done",
                IngestProgress::AlreadyImported { .. } => "already_imported",
            })
            .collect();
        assert_eq!(
            stages,
            vec!["reading", "hashing", "parsing", "persisting", "done"],
            "progress stages should fire in canonical order"
        );
    });
}

#[test]
fn ingest_duplicate_returns_already_imported_without_second_insert() {
    rt().block_on(async {
        let pool = in_memory_pool().await;
        let path = parser_fixture_path("icmarkets-xauusd-2024-12.htm");

        let first = run_inner(&pool, &path, &mut |_| {})
            .await
            .expect("first ingest");
        let first_id = match first {
            IngestOutcome::Stored { id, .. } => id,
            other => panic!("expected Stored, got {other:?}"),
        };

        let mut second_progress = Collector::new();
        let second = run_inner(&pool, &path, &mut |p| second_progress.0.push(p))
            .await
            .expect("second ingest");
        match second {
            IngestOutcome::AlreadyImported { id, kind } => {
                assert_eq!(id, first_id, "dedup should return existing id");
                assert_eq!(kind, StoredKind::Single);
            }
            other => panic!("expected AlreadyImported, got {other:?}"),
        }

        let count = phalanx_repository::backtest_runs::count(&pool)
            .await
            .expect("count");
        assert_eq!(count, 1, "duplicate should NOT add a second row");

        // The dedup path emits Reading + Hashing + AlreadyImported (no
        // Parsing / Persisting / Done).
        let last = second_progress.0.last().expect("at least one event");
        assert!(
            matches!(last, IngestProgress::AlreadyImported { .. }),
            "last event should be AlreadyImported, got {last:?}"
        );
        assert!(
            !second_progress
                .0
                .iter()
                .any(|p| matches!(p, IngestProgress::Parsing { .. })),
            "dedup short-circuit should NOT emit Parsing"
        );
    });
}

#[test]
fn ingest_nonexistent_path_returns_io_error() {
    rt().block_on(async {
        let pool = in_memory_pool().await;
        let bogus = Path::new("/this/path/definitely/does/not/exist.htm");
        let mut emit_count = 0usize;
        let err = run_inner(&pool, bogus, &mut |_| {
            emit_count += 1;
        })
        .await
        .expect_err("expected error");
        match err {
            AppError::Io(io) => assert_eq!(io.kind(), std::io::ErrorKind::NotFound),
            other => panic!("expected AppError::Io, got {other:?}"),
        }
        assert_eq!(
            emit_count, 0,
            "no progress events should fire on path-validation failure"
        );
    });
}

#[test]
fn ingest_non_htm_extension_returns_other_error() {
    rt().block_on(async {
        let pool = in_memory_pool().await;
        // The host crate's own Cargo.toml definitely exists and is .toml.
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        assert!(path.is_file(), "Cargo.toml should exist");
        let err = run_inner(&pool, &path, &mut |_| {})
            .await
            .expect_err("expected Err");
        match err {
            AppError::Other(msg) => assert!(
                msg.contains("Not an .htm/.html file"),
                "msg should be actionable, got: {msg}"
            ),
            other => panic!("expected AppError::Other, got {other:?}"),
        }
    });
}

#[test]
fn ingest_optimization_fixture_routes_to_optimization_runs() {
    rt().block_on(async {
        let pool = in_memory_pool().await;
        let path = parser_fixture_path("alpari-eurusd-2024-q2-optimization.htm");
        assert!(path.is_file(), "optimization fixture not found");

        let outcome = run_inner(&pool, &path, &mut |_| {})
            .await
            .expect("ingest succeeds");
        match outcome {
            IngestOutcome::Stored { id, kind } => {
                assert!(!id.is_empty());
                assert_eq!(
                    kind,
                    StoredKind::Optimization,
                    "alpari fixture should route to Optimization variant"
                );
            }
            other => panic!("expected Stored::Optimization, got {other:?}"),
        }

        // Single-runs table should be untouched.
        let single_count = phalanx_repository::backtest_runs::count(&pool)
            .await
            .unwrap();
        assert_eq!(single_count, 0, "optimization should NOT land in backtest_runs");

        // Optimization-runs table should have exactly one row.
        let opt_count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM optimization_runs WHERE deleted_at IS NULL",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(opt_count.0, 1, "exactly one row in optimization_runs");
    });
}

#[test]
fn ingest_mismatched_trade_count_returns_parser_error() {
    rt().block_on(async {
        let pool = in_memory_pool().await;

        // Synthesise a fixture with header.total_trades=10 but only 2
        // trade rows present — same shape as the parser crate's
        // `parse_report_fires_trade_count_mismatch` test.
        let html = r#"<html><body>
        <table>
          <tr><td>Symbol</td><td colspan="5">EURUSD</td></tr>
          <tr><td>Period</td><td colspan="5">H1 2024.01.01 00:00 - 2024.06.30 23:59</td></tr>
          <tr><td>Bars in test</td><td>1000</td><td>Ticks modelled</td><td>1000</td><td>Modelling quality</td><td>99.00%</td></tr>
          <tr><td>Initial deposit</td><td colspan="5">10000.00</td></tr>
          <tr><td>Spread</td><td colspan="5">Current</td></tr>
          <tr><td>Total net profit</td><td>50.00</td><td>Gross profit</td><td>150.00</td><td>Gross loss</td><td>-100.00</td></tr>
          <tr><td>Profit factor</td><td>1.50</td><td>Expected payoff</td><td>25.00</td></tr>
          <tr><td>Absolute drawdown</td><td>0.00</td><td>Maximal drawdown</td><td>100.00 (1.00%)</td><td>Relative drawdown</td><td>1.00% (100.00)</td></tr>
          <tr><td>Total trades</td><td>10</td></tr>
        </table>
        <table>
          <tr><th>#</th><th>Time</th><th>Type</th><th>Order</th><th>Size</th><th>Price</th><th>S/L</th><th>T/P</th><th>Profit</th><th>Balance</th></tr>
          <tr><td>1</td><td>2024.01.02 09:00</td><td>buy</td><td>1</td><td>0.10</td><td>1.0850</td><td></td><td></td><td></td><td></td></tr>
          <tr><td>2</td><td>2024.01.02 14:00</td><td>t/p</td><td>1</td><td>0.10</td><td>1.0900</td><td></td><td></td><td>50.00</td><td>10050.00</td></tr>
        </table>
        </body></html>"#;

        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("bad-trade-count.htm");
        tokio::fs::write(&path, html.as_bytes()).await.unwrap();

        let err = run_inner(&pool, &path, &mut |_| {})
            .await
            .expect_err("expected mismatch error");
        match err {
            AppError::Parser(p) => {
                let msg = p.to_string();
                assert!(
                    msg.contains("trade-count mismatch") || msg.contains("10"),
                    "expected TradeCountMismatch, got: {msg}"
                );
            }
            other => panic!("expected AppError::Parser, got {other:?}"),
        }

        // Nothing should have been persisted on a parser failure.
        let count = phalanx_repository::backtest_runs::count(&pool)
            .await
            .unwrap();
        assert_eq!(count, 0, "failed parse must not insert any row");
    });
}
