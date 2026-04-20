//! Integration tests for the `backtest_runs` + `optimization_runs`
//! repository modules.
//!
//! Tests run against `sqlite::memory:` so they finish in milliseconds
//! without touching disk. The migration runner in `crate::migrate` is
//! invoked through `init_database` (which would create a file-backed
//! pool); in-memory tests use the `MIGRATOR` static directly.

use std::str::FromStr;

use chrono::NaiveDateTime;
use phalanx_domain::backtest::{
    BrokerLabel, EquityPoint, EquityPointKind, Locale, Mt4Build, Operation, SummaryMetrics, Trade,
    TradeKind,
};
use phalanx_repository::backtest_runs::{
    self, BacktestRunRow, SingleRunInput,
};
use phalanx_repository::optimization_runs::{
    self, OptimizationRunInput, OptimizationRunRow,
};
use phalanx_repository::{migrate, RepositoryError};
use pretty_assertions::assert_eq;
use rust_decimal::Decimal;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;

// ─── Setup helpers ──────────────────────────────────────────────────

async fn fresh_pool() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1) // single conn so :memory: shares state
        .connect("sqlite::memory:")
        .await
        .expect("connect in-memory sqlite");
    migrate::run(&pool).await.expect("run migrations");
    pool
}

fn ts(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap()
}

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

fn sample_header() -> SummaryMetrics {
    SummaryMetrics {
        initial_deposit: dec("10000.00"),
        total_net_profit: dec("3142.55"),
        gross_profit: dec("9876.40"),
        gross_loss: dec("-6733.85"),
        profit_factor: Some(dec("1.47")),
        expected_payoff: Some(dec("15.71")),
        absolute_drawdown: dec("412.30"),
        maximal_drawdown_abs: dec("1247.85"),
        maximal_drawdown_pct: 10.42,
        relative_drawdown_pct: 10.42,
        relative_drawdown_abs: dec("1247.85"),
        sharpe_ratio: None,
        total_trades: 2,
        modelling_quality_pct: 99.90,
        symbol: "XAUUSD".into(),
        period_label: "1 Hour (H1)".into(),
        period_start: ts("2024-01-01T00:00:00"),
        period_end: ts("2024-12-31T23:59:00"),
        spread_label: "Current (20)".into(),
    }
}

fn sample_trades() -> Vec<Trade> {
    vec![
        Trade::RoundTrip {
            open: Operation {
                time: ts("2024-01-02T09:00:00"),
                kind: TradeKind::Buy,
                order: 1,
                size: dec("0.10"),
                price: dec("2071.45"),
                sl: Some(dec("2061.45")),
                tp: Some(dec("2086.45")),
                profit: None,
                balance_after: None,
            },
            close: Operation {
                time: ts("2024-01-02T14:00:00"),
                kind: TradeKind::TakeProfit,
                order: 1,
                size: dec("0.10"),
                price: dec("2086.45"),
                sl: Some(dec("2061.45")),
                tp: Some(dec("2086.45")),
                profit: Some(dec("150.00")),
                balance_after: Some(dec("10150.00")),
            },
        },
        Trade::BalanceEvent {
            time: ts("2024-06-01T12:00:00"),
            kind: TradeKind::Deposit,
            amount: dec("500.00"),
        },
    ]
}

fn sample_equity() -> Vec<EquityPoint> {
    vec![
        EquityPoint {
            time: ts("2024-01-01T00:00:00"),
            balance: dec("10000.00"),
            kind: EquityPointKind::Initial,
        },
        EquityPoint {
            time: ts("2024-01-02T09:00:00"),
            balance: dec("10000.00"),
            kind: EquityPointKind::PreTrade,
        },
        EquityPoint {
            time: ts("2024-01-02T14:00:00"),
            balance: dec("10150.00"),
            kind: EquityPointKind::PostTrade,
        },
    ]
}

fn sample_input<'a>(
    source_hash: &'a str,
    source_path: &'a str,
    broker: &'a BrokerLabel,
    header: &'a SummaryMetrics,
    trades: &'a [Trade],
    equity: &'a [EquityPoint],
) -> SingleRunInput<'a> {
    SingleRunInput {
        source_hash,
        source_path,
        encoding: "utf-8",
        locale: Locale::Dot,
        build: Mt4Build::Known { build: 1380 },
        broker,
        header,
        trades,
        equity,
    }
}

// ─── Tests ──────────────────────────────────────────────────────────

#[tokio::test]
async fn insert_single_run_and_find_by_source_hash() {
    let pool = fresh_pool().await;
    let broker = BrokerLabel { raw: "IC Markets-Demo".into() };
    let header = sample_header();
    let trades = sample_trades();
    let equity = sample_equity();

    let id = backtest_runs::insert_single_run(
        &pool,
        sample_input(
            "abc123",
            "C:/fake/report.htm",
            &broker,
            &header,
            &trades,
            &equity,
        ),
    )
    .await
    .expect("insert");

    let found = backtest_runs::find_by_source_hash(&pool, "abc123")
        .await
        .expect("find");
    assert_eq!(found, Some(id));

    // Unknown hash returns None.
    let missing = backtest_runs::find_by_source_hash(&pool, "doesnotexist")
        .await
        .expect("find missing");
    assert_eq!(missing, None);
}

#[tokio::test]
async fn duplicate_source_hash_errors_with_unique_violation() {
    let pool = fresh_pool().await;
    let broker = BrokerLabel { raw: "IC Markets-Demo".into() };
    let header = sample_header();
    let trades = sample_trades();
    let equity = sample_equity();

    let _ = backtest_runs::insert_single_run(
        &pool,
        sample_input("dup-hash", "p1.htm", &broker, &header, &trades, &equity),
    )
    .await
    .expect("first insert");

    let err = backtest_runs::insert_single_run(
        &pool,
        sample_input("dup-hash", "p2.htm", &broker, &header, &trades, &equity),
    )
    .await
    .expect_err("second insert should fail UNIQUE");
    assert!(
        matches!(err, RepositoryError::Sqlx(_)),
        "expected Sqlx variant, got {err:?}"
    );
}

#[tokio::test]
async fn get_by_id_round_trips_full_row() {
    let pool = fresh_pool().await;
    let broker = BrokerLabel { raw: "Pepperstone-Demo".into() };
    let header = sample_header();
    let trades = sample_trades();
    let equity = sample_equity();

    let id = backtest_runs::insert_single_run(
        &pool,
        sample_input(
            "round-trip",
            "C:/fake/round.htm",
            &broker,
            &header,
            &trades,
            &equity,
        ),
    )
    .await
    .expect("insert");

    let row: BacktestRunRow = backtest_runs::get_by_id(&pool, &id)
        .await
        .expect("get_by_id")
        .expect("row exists");

    assert_eq!(row.id, id);
    assert_eq!(row.source_hash, "round-trip");
    assert_eq!(row.source_path, "C:/fake/round.htm");
    assert_eq!(row.encoding, "utf-8");
    assert_eq!(row.locale, Locale::Dot);
    assert_eq!(row.mt4_build, Some(1380));
    assert_eq!(row.broker_label.raw, "Pepperstone-Demo");
    assert_eq!(row.header, header, "SummaryMetrics round-trip");
    assert_eq!(row.trades, trades);
    assert_eq!(row.equity_points, equity);
}

#[tokio::test]
async fn get_by_id_returns_none_for_unknown_id() {
    let pool = fresh_pool().await;
    let row = backtest_runs::get_by_id(&pool, "does-not-exist")
        .await
        .expect("get");
    assert!(row.is_none());
}

#[tokio::test]
async fn list_recent_returns_newest_first_and_count_matches() {
    let pool = fresh_pool().await;
    let broker = BrokerLabel { raw: "IC Markets-Demo".into() };
    let header = sample_header();
    let trades = sample_trades();
    let equity = sample_equity();

    // Insert 5 rows with distinct source hashes. Sleep briefly between
    // inserts so the DEFAULT created_at timestamps are strictly
    // increasing (UUID v7 is millisecond-resolution; SQLite strftime
    // also millisecond-resolution).
    let mut ids = Vec::new();
    for i in 0..5 {
        let hash = format!("hash-{i}");
        let path = format!("p-{i}.htm");
        let id = backtest_runs::insert_single_run(
            &pool,
            sample_input(&hash, &path, &broker, &header, &trades, &equity),
        )
        .await
        .unwrap();
        ids.push(id);
        tokio::time::sleep(std::time::Duration::from_millis(2)).await;
    }

    let count = backtest_runs::count(&pool).await.unwrap();
    assert_eq!(count, 5);

    // list_recent with limit=3 returns the last 3 inserted, newest first.
    let recent = backtest_runs::list_recent(&pool, 3).await.unwrap();
    assert_eq!(recent.len(), 3);
    assert_eq!(recent[0].id, ids[4], "newest first");
    assert_eq!(recent[1].id, ids[3]);
    assert_eq!(recent[2].id, ids[2]);

    // limit=10 returns all 5.
    let all = backtest_runs::list_recent(&pool, 10).await.unwrap();
    assert_eq!(all.len(), 5);
    assert_eq!(all[0].id, ids[4]);
    assert_eq!(all[4].id, ids[0]);
}

#[tokio::test]
async fn optimization_run_insert_find_get_round_trip() {
    let pool = fresh_pool().await;
    let broker = BrokerLabel { raw: "Alpari-Demo".into() };
    let parameter_sets_json = r#"[{"params":{"ATRPeriod":"14","Risk":"1.0"},"profit":"123.45","total_trades":50,"profit_factor":"1.50","expected_payoff":"2.47","drawdown_pct":4.20}]"#;

    let id = optimization_runs::insert_optimization_run(
        &pool,
        OptimizationRunInput {
            source_hash: "opt-hash-1",
            source_path: "C:/fake/opt.htm",
            encoding: "utf-8",
            locale: Locale::Dot,
            build: Mt4Build::Unknown,
            broker: &broker,
            symbol: "EURUSD",
            period_label: "(optimisation)",
            period_start: ts("2024-04-01T00:00:00"),
            period_end: ts("2024-06-30T23:59:00"),
            parameter_set_count: 1,
            parameter_sets_json,
        },
    )
    .await
    .expect("insert optimization");

    let found = optimization_runs::find_by_source_hash(&pool, "opt-hash-1")
        .await
        .expect("find");
    assert_eq!(found.as_deref(), Some(id.as_str()));

    let missing = optimization_runs::find_by_source_hash(&pool, "nope")
        .await
        .unwrap();
    assert_eq!(missing, None);

    let row: OptimizationRunRow = optimization_runs::get_by_id(&pool, &id)
        .await
        .expect("get")
        .expect("row exists");
    assert_eq!(row.id, id);
    assert_eq!(row.source_hash, "opt-hash-1");
    assert_eq!(row.encoding, "utf-8");
    assert_eq!(row.locale, Locale::Dot);
    assert_eq!(row.mt4_build, None);
    assert_eq!(row.broker_label.raw, "Alpari-Demo");
    assert_eq!(row.symbol, "EURUSD");
    assert_eq!(row.period_label, "(optimisation)");
    assert_eq!(row.parameter_set_count, 1);
    assert_eq!(row.parameter_sets_json, parameter_sets_json);
}

#[tokio::test]
async fn schema_versions_records_version_2_after_phase_1_migration() {
    // Sanity: the new migration ran and recorded its schema version.
    let pool = fresh_pool().await;
    let v: (i64,) = sqlx::query_as("SELECT version FROM schema_versions WHERE version = 2")
        .fetch_one(&pool)
        .await
        .expect("schema_versions row 2 should exist after Plan 01-02 migration");
    assert_eq!(v.0, 2);
}
