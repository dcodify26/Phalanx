//! Repository writes + reads for the `backtest_runs` table.
//!
//! Plan 01-02 Task 2 — the contract Plan 01-03's Tauri ingest service
//! calls. The crate owns the SQL; the service layer destructures the
//! parser's `ParsedReport::Single(SingleRun)` into the typed input
//! struct and calls `insert_single_run`.
//!
//! Module boundary discipline (avoids `phalanx-mt4-parser` ↔
//! `phalanx-repository` circularity): this module accepts the shared
//! `phalanx_domain::backtest::*` types only — never `SingleRun` from
//! the parser crate. The parser crate already re-exports those domain
//! types, so the service layer can write `let SingleRun { header,
//! trades, equity, .. } = parsed;` and pass the borrows in.
//!
//! Decimal handling: the workspace's `rust_decimal/serde-str` feature
//! makes `Decimal::to_string()` the canonical wire format. We bind
//! TEXT to SQLite both on insert and on read; `Decimal::from_str_exact`
//! reconstructs without precision loss on `get_by_id`.
//!
//! Trades + equity vectors are persisted as JSON in `trades_json` and
//! `equity_points_json` per RESEARCH §13. Plan 4 may decide to
//! normalise into separate trade_log / equity_points tables once query
//! patterns settle.
//!
//! All queries are runtime-checked `sqlx::query(...).bind(...)` — the
//! `.sqlx/` cache stays empty until later phases choose to opt into
//! `sqlx::query!` macros (Plan 00-02 SUMMARY discipline preserved).

use std::str::FromStr;

use chrono::{DateTime, NaiveDateTime, Utc};
use phalanx_domain::backtest::{
    BrokerLabel, EquityPoint, Locale, Mt4Build, SummaryMetrics, Trade,
};
use rust_decimal::Decimal;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::RepositoryError;

// ─── Input shape ────────────────────────────────────────────────────

/// All fields needed to write one row into `backtest_runs`.
///
/// Borrowed so callers don't have to clone the parser's
/// `SingleRun.trades` / `equity` vectors when they're already on hand.
/// The service layer in Plan 01-03 will look like:
/// ```ignore
/// let id = backtest_runs::insert_single_run(&state.db, SingleRunInput {
///     source_hash: &hash_hex,
///     source_path: &path.to_string_lossy(),
///     encoding: &single.encoding,
///     locale: single.locale,
///     build: single.build,
///     broker: &single.broker,
///     header: &single.header,
///     trades: &single.trades,
///     equity: &single.equity,
/// }).await?;
/// ```
pub struct SingleRunInput<'a> {
    pub source_hash: &'a str,
    pub source_path: &'a str,
    pub encoding: &'a str,
    pub locale: Locale,
    pub build: Mt4Build,
    pub broker: &'a BrokerLabel,
    pub header: &'a SummaryMetrics,
    pub trades: &'a [Trade],
    pub equity: &'a [EquityPoint],
}

// ─── Output shape ───────────────────────────────────────────────────

/// Read shape — mirrors the table columns.
///
/// `header` is the round-trippable `SummaryMetrics` reconstructed from
/// the individual columns; Plan 01-03's IPC layer maps this to a
/// `tauri-specta` type. Plan 04's UI consumes `trades` + `equity_points`
/// for the virtualised trade table + Lightweight Charts curve.
#[derive(Debug, Clone, PartialEq)]
pub struct BacktestRunRow {
    pub id: String,
    pub source_hash: String,
    pub source_path: String,
    pub encoding: String,
    pub locale: Locale,
    pub mt4_build: Option<u32>,
    pub broker_label: BrokerLabel,
    pub header: SummaryMetrics,
    pub trades: Vec<Trade>,
    pub equity_points: Vec<EquityPoint>,
    pub created_at: DateTime<Utc>,
}

// ─── Helpers ────────────────────────────────────────────────────────

fn locale_to_sql(locale: Locale) -> &'static str {
    match locale {
        Locale::Dot => "dot",
        Locale::Comma => "comma",
    }
}

fn locale_from_sql(s: &str) -> Result<Locale, RepositoryError> {
    match s {
        "dot" => Ok(Locale::Dot),
        "comma" => Ok(Locale::Comma),
        other => Err(RepositoryError::InvalidStoragePath(format!(
            "invalid locale value in DB: {other}"
        ))),
    }
}

fn mt4_build_to_sql(build: Mt4Build) -> Option<i64> {
    match build {
        Mt4Build::Known { build } => Some(build as i64),
        Mt4Build::Unknown => None,
    }
}

fn mt4_build_from_sql(value: Option<i64>) -> Mt4Build {
    match value {
        Some(n) if n >= 0 => Mt4Build::Known { build: n as u32 },
        _ => Mt4Build::Unknown,
    }
}

fn parse_decimal_text(s: &str) -> Result<Decimal, RepositoryError> {
    Decimal::from_str(s).map_err(|e| {
        RepositoryError::InvalidStoragePath(format!(
            "failed to parse Decimal from DB text {s:?}: {e}"
        ))
    })
}

fn parse_decimal_text_optional(s: Option<&str>) -> Result<Option<Decimal>, RepositoryError> {
    match s {
        None => Ok(None),
        Some(v) => Ok(Some(parse_decimal_text(v)?)),
    }
}

fn parse_naive_datetime(s: &str) -> Result<NaiveDateTime, RepositoryError> {
    // Stored as ISO-8601 (RFC3339-style without timezone) by serde of
    // chrono's NaiveDateTime, e.g. `2024-01-01T00:00:00`.
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f"))
        .map_err(|e| {
            RepositoryError::InvalidStoragePath(format!(
                "failed to parse NaiveDateTime from DB text {s:?}: {e}"
            ))
        })
}

fn parse_created_at(s: &str) -> Result<DateTime<Utc>, RepositoryError> {
    // Migration default: `strftime('%Y-%m-%dT%H:%M:%fZ','now')` →
    // e.g. `2026-04-19T12:34:56.789Z`.
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| {
            RepositoryError::InvalidStoragePath(format!(
                "failed to parse created_at {s:?}: {e}"
            ))
        })
}

// ─── Public API ─────────────────────────────────────────────────────

/// Insert one parsed single-run backtest. Returns the freshly-minted
/// UUID v7 ID as a string.
///
/// `source_hash` is the SHA-256 hex of the raw `.htm` bytes; the
/// underlying column has UNIQUE so re-importing the same file produces
/// `Err(RepositoryError::Sqlx(_))` whose underlying SQLite error code
/// is `2067` (SQLITE_CONSTRAINT_UNIQUE). Plan 01-03's service layer
/// translates that into `AppError::AlreadyImported` for the user-facing
/// path.
pub async fn insert_single_run(
    pool: &SqlitePool,
    input: SingleRunInput<'_>,
) -> Result<String, RepositoryError> {
    let id = Uuid::now_v7().to_string();
    let trades_json = serde_json::to_string(input.trades)?;
    let equity_json = serde_json::to_string(input.equity)?;

    sqlx::query(
        "INSERT INTO backtest_runs (\
            id, source_hash, source_path, encoding, locale, mt4_build, broker_label, \
            symbol, period_label, period_start, period_end, modelling_quality_pct, \
            initial_deposit, total_net_profit, gross_profit, gross_loss, \
            profit_factor, expected_payoff, absolute_drawdown, maximal_drawdown_abs, \
            maximal_drawdown_pct, relative_drawdown_pct, relative_drawdown_abs, \
            sharpe_ratio, total_trades, spread_label, trades_json, equity_points_json\
         ) VALUES (\
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, \
            ?8, ?9, ?10, ?11, ?12, \
            ?13, ?14, ?15, ?16, \
            ?17, ?18, ?19, ?20, \
            ?21, ?22, ?23, \
            ?24, ?25, ?26, ?27, ?28\
         )",
    )
    .bind(&id)
    .bind(input.source_hash)
    .bind(input.source_path)
    .bind(input.encoding)
    .bind(locale_to_sql(input.locale))
    .bind(mt4_build_to_sql(input.build))
    .bind(&input.broker.raw)
    .bind(&input.header.symbol)
    .bind(&input.header.period_label)
    .bind(input.header.period_start.format("%Y-%m-%dT%H:%M:%S").to_string())
    .bind(input.header.period_end.format("%Y-%m-%dT%H:%M:%S").to_string())
    .bind(input.header.modelling_quality_pct)
    .bind(input.header.initial_deposit.to_string())
    .bind(input.header.total_net_profit.to_string())
    .bind(input.header.gross_profit.to_string())
    .bind(input.header.gross_loss.to_string())
    .bind(input.header.profit_factor.map(|d| d.to_string()))
    .bind(input.header.expected_payoff.map(|d| d.to_string()))
    .bind(input.header.absolute_drawdown.to_string())
    .bind(input.header.maximal_drawdown_abs.to_string())
    .bind(input.header.maximal_drawdown_pct)
    .bind(input.header.relative_drawdown_pct)
    .bind(input.header.relative_drawdown_abs.to_string())
    .bind(input.header.sharpe_ratio.map(|d| d.to_string()))
    .bind(input.header.total_trades as i64)
    .bind(&input.header.spread_label)
    .bind(trades_json)
    .bind(equity_json)
    .execute(pool)
    .await?;

    Ok(id)
}

/// Look up the existing `backtest_runs.id` for a given source hash.
/// Returns `None` if the hash hasn't been ingested yet — Plan 01-03's
/// service layer uses this for the dedup-before-parse short-circuit.
pub async fn find_by_source_hash(
    pool: &SqlitePool,
    source_hash: &str,
) -> Result<Option<String>, RepositoryError> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM backtest_runs WHERE source_hash = ?1 AND deleted_at IS NULL",
    )
    .bind(source_hash)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(id,)| id))
}

/// Fetch one row by ID, fully deserialised. Returns `None` if the ID
/// isn't found (or has been soft-deleted).
pub async fn get_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<BacktestRunRow>, RepositoryError> {
    let row: Option<RawRow> = sqlx::query_as::<_, RawRow>(SELECT_COLUMNS)
        .bind(id)
        .fetch_optional(pool)
        .await?;
    match row {
        None => Ok(None),
        Some(r) => Ok(Some(r.try_into()?)),
    }
}

/// List the most recent N rows, newest first, excluding soft-deleted.
pub async fn list_recent(
    pool: &SqlitePool,
    limit: i64,
) -> Result<Vec<BacktestRunRow>, RepositoryError> {
    let rows: Vec<RawRow> = sqlx::query_as::<_, RawRow>(LIST_RECENT_SQL)
        .bind(limit)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(BacktestRunRow::try_from).collect()
}

/// Count non-soft-deleted rows.
pub async fn count(pool: &SqlitePool) -> Result<i64, RepositoryError> {
    let row: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM backtest_runs WHERE deleted_at IS NULL")
            .fetch_one(pool)
            .await?;
    Ok(row.0)
}

// ─── Raw row + conversion ───────────────────────────────────────────

const SELECT_COLUMNS: &str = "SELECT \
    id, source_hash, source_path, encoding, locale, mt4_build, broker_label, \
    symbol, period_label, period_start, period_end, modelling_quality_pct, \
    initial_deposit, total_net_profit, gross_profit, gross_loss, \
    profit_factor, expected_payoff, absolute_drawdown, maximal_drawdown_abs, \
    maximal_drawdown_pct, relative_drawdown_pct, relative_drawdown_abs, \
    sharpe_ratio, total_trades, spread_label, trades_json, equity_points_json, \
    created_at \
    FROM backtest_runs WHERE id = ?1 AND deleted_at IS NULL";

const LIST_RECENT_SQL: &str = "SELECT \
    id, source_hash, source_path, encoding, locale, mt4_build, broker_label, \
    symbol, period_label, period_start, period_end, modelling_quality_pct, \
    initial_deposit, total_net_profit, gross_profit, gross_loss, \
    profit_factor, expected_payoff, absolute_drawdown, maximal_drawdown_abs, \
    maximal_drawdown_pct, relative_drawdown_pct, relative_drawdown_abs, \
    sharpe_ratio, total_trades, spread_label, trades_json, equity_points_json, \
    created_at \
    FROM backtest_runs WHERE deleted_at IS NULL \
    ORDER BY created_at DESC, id DESC LIMIT ?1";

#[derive(sqlx::FromRow)]
struct RawRow {
    id: String,
    source_hash: String,
    source_path: String,
    encoding: String,
    locale: String,
    mt4_build: Option<i64>,
    broker_label: String,
    symbol: String,
    period_label: String,
    period_start: String,
    period_end: String,
    modelling_quality_pct: f64,
    initial_deposit: String,
    total_net_profit: String,
    gross_profit: String,
    gross_loss: String,
    profit_factor: Option<String>,
    expected_payoff: Option<String>,
    absolute_drawdown: String,
    maximal_drawdown_abs: String,
    maximal_drawdown_pct: f64,
    relative_drawdown_pct: f64,
    relative_drawdown_abs: String,
    sharpe_ratio: Option<String>,
    total_trades: i64,
    spread_label: String,
    trades_json: String,
    equity_points_json: String,
    created_at: String,
}

impl TryFrom<RawRow> for BacktestRunRow {
    type Error = RepositoryError;

    fn try_from(r: RawRow) -> Result<Self, Self::Error> {
        let header = SummaryMetrics {
            initial_deposit: parse_decimal_text(&r.initial_deposit)?,
            total_net_profit: parse_decimal_text(&r.total_net_profit)?,
            gross_profit: parse_decimal_text(&r.gross_profit)?,
            gross_loss: parse_decimal_text(&r.gross_loss)?,
            profit_factor: parse_decimal_text_optional(r.profit_factor.as_deref())?,
            expected_payoff: parse_decimal_text_optional(r.expected_payoff.as_deref())?,
            absolute_drawdown: parse_decimal_text(&r.absolute_drawdown)?,
            maximal_drawdown_abs: parse_decimal_text(&r.maximal_drawdown_abs)?,
            maximal_drawdown_pct: r.maximal_drawdown_pct,
            relative_drawdown_pct: r.relative_drawdown_pct,
            relative_drawdown_abs: parse_decimal_text(&r.relative_drawdown_abs)?,
            sharpe_ratio: parse_decimal_text_optional(r.sharpe_ratio.as_deref())?,
            total_trades: r.total_trades as u32,
            modelling_quality_pct: r.modelling_quality_pct,
            symbol: r.symbol,
            period_label: r.period_label,
            period_start: parse_naive_datetime(&r.period_start)?,
            period_end: parse_naive_datetime(&r.period_end)?,
            spread_label: r.spread_label,
        };
        let trades: Vec<Trade> = serde_json::from_str(&r.trades_json)?;
        let equity_points: Vec<EquityPoint> = serde_json::from_str(&r.equity_points_json)?;

        Ok(BacktestRunRow {
            id: r.id,
            source_hash: r.source_hash,
            source_path: r.source_path,
            encoding: r.encoding,
            locale: locale_from_sql(&r.locale)?,
            mt4_build: match mt4_build_from_sql(r.mt4_build) {
                Mt4Build::Known { build } => Some(build),
                Mt4Build::Unknown => None,
            },
            broker_label: BrokerLabel { raw: r.broker_label },
            header,
            trades,
            equity_points,
            created_at: parse_created_at(&r.created_at)?,
        })
    }
}
