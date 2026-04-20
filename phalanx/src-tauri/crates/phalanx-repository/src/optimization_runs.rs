//! Repository writes + reads for the `optimization_runs` table.
//!
//! Plan 01-02 Task 2 — the contract Plan 01-03's Tauri ingest service
//! calls when the parser emits `ParsedReport::Optimization(_)`.
//!
//! Symmetric with `backtest_runs.rs` but slimmer: optimisation reports
//! are stored as one row per imported file, with the parameter-set
//! table itself persisted as JSON in `parameter_sets_json`. Phase 2/4
//! renders the parameter table in UI; Phase 1 just routes + stores.
//!
//! The caller pre-serialises the parameter sets to JSON so this module
//! stays decoupled from the parser's `OptimizationSummary` /
//! `ParameterSet` types — that keeps `phalanx-mt4-parser` and
//! `phalanx-repository` from forming a circular dep.

use chrono::{DateTime, NaiveDateTime, Utc};
use phalanx_domain::backtest::{BrokerLabel, Locale, Mt4Build};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::RepositoryError;

// Helper re-implementations so this module doesn't reach into
// `backtest_runs`'s private helpers. Identical semantics; the two
// modules stay decoupled even though they share the same locale +
// mt4_build + datetime serialisation contract.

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

fn parse_naive_datetime(s: &str) -> Result<NaiveDateTime, RepositoryError> {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f"))
        .map_err(|e| {
            RepositoryError::InvalidStoragePath(format!(
                "failed to parse NaiveDateTime from DB text {s:?}: {e}"
            ))
        })
}

fn parse_created_at(s: &str) -> Result<DateTime<Utc>, RepositoryError> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| {
            RepositoryError::InvalidStoragePath(format!(
                "failed to parse created_at {s:?}: {e}"
            ))
        })
}

// ─── Input shape ────────────────────────────────────────────────────

/// All fields needed to write one row into `optimization_runs`.
///
/// `parameter_sets_json` is supplied pre-serialised by the caller so
/// this crate doesn't depend on `phalanx-mt4-parser`. The Plan 01-03
/// service layer does:
/// ```ignore
/// let json = serde_json::to_string(&optimization.summary.parameter_sets)?;
/// optimization_runs::insert_optimization_run(&state.db, OptimizationRunInput {
///     source_hash: &hash_hex,
///     source_path: &path.to_string_lossy(),
///     encoding: &optimization.encoding,
///     locale: optimization.locale,
///     build: optimization.build,
///     broker: &optimization.broker,
///     symbol: &optimization.summary_symbol_or_default(),
///     period_label: "(optimisation)",
///     period_start: now_or_default(),
///     period_end: now_or_default(),
///     parameter_set_count: optimization.summary.parameter_set_count,
///     parameter_sets_json: &json,
/// }).await?;
/// ```
pub struct OptimizationRunInput<'a> {
    pub source_hash: &'a str,
    pub source_path: &'a str,
    pub encoding: &'a str,
    pub locale: Locale,
    pub build: Mt4Build,
    pub broker: &'a BrokerLabel,
    pub symbol: &'a str,
    pub period_label: &'a str,
    pub period_start: NaiveDateTime,
    pub period_end: NaiveDateTime,
    pub parameter_set_count: u32,
    /// Already-serialised `Vec<ParameterSet>` JSON. The caller owns the
    /// type so `phalanx-repository` doesn't pull `phalanx-mt4-parser`.
    pub parameter_sets_json: &'a str,
}

// ─── Output shape ───────────────────────────────────────────────────

/// Read shape — mirrors the table columns. `parameter_sets_json` is
/// returned as the raw string so the caller (Plan 01-03 IPC + Plan 04
/// UI) can decide whether to deserialise into the parser's typed
/// `ParameterSet` or just hand the JSON to a TS consumer.
#[derive(Debug, Clone, PartialEq)]
pub struct OptimizationRunRow {
    pub id: String,
    pub source_hash: String,
    pub source_path: String,
    pub encoding: String,
    pub locale: Locale,
    pub mt4_build: Option<u32>,
    pub broker_label: BrokerLabel,
    pub symbol: String,
    pub period_label: String,
    pub period_start: NaiveDateTime,
    pub period_end: NaiveDateTime,
    pub parameter_set_count: u32,
    pub parameter_sets_json: String,
    pub created_at: DateTime<Utc>,
}

// ─── Public API ─────────────────────────────────────────────────────

/// Insert one parsed optimisation report. Returns the freshly-minted
/// UUID v7 ID as a string. UNIQUE on `source_hash` enforces dedup.
pub async fn insert_optimization_run(
    pool: &SqlitePool,
    input: OptimizationRunInput<'_>,
) -> Result<String, RepositoryError> {
    let id = Uuid::now_v7().to_string();

    sqlx::query(
        "INSERT INTO optimization_runs (\
            id, source_hash, source_path, encoding, locale, mt4_build, broker_label, \
            symbol, period_label, period_start, period_end, \
            parameter_set_count, parameter_sets_json\
         ) VALUES (\
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, \
            ?8, ?9, ?10, ?11, \
            ?12, ?13\
         )",
    )
    .bind(&id)
    .bind(input.source_hash)
    .bind(input.source_path)
    .bind(input.encoding)
    .bind(locale_to_sql(input.locale))
    .bind(mt4_build_to_sql(input.build))
    .bind(&input.broker.raw)
    .bind(input.symbol)
    .bind(input.period_label)
    .bind(input.period_start.format("%Y-%m-%dT%H:%M:%S").to_string())
    .bind(input.period_end.format("%Y-%m-%dT%H:%M:%S").to_string())
    .bind(input.parameter_set_count as i64)
    .bind(input.parameter_sets_json)
    .execute(pool)
    .await?;

    Ok(id)
}

/// Look up the existing `optimization_runs.id` for a given source hash.
pub async fn find_by_source_hash(
    pool: &SqlitePool,
    source_hash: &str,
) -> Result<Option<String>, RepositoryError> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM optimization_runs WHERE source_hash = ?1 AND deleted_at IS NULL",
    )
    .bind(source_hash)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(id,)| id))
}

/// Fetch one row by ID, fully deserialised. Returns `None` if not found.
pub async fn get_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<OptimizationRunRow>, RepositoryError> {
    let row: Option<RawRow> = sqlx::query_as::<_, RawRow>(
        "SELECT id, source_hash, source_path, encoding, locale, mt4_build, broker_label, \
            symbol, period_label, period_start, period_end, \
            parameter_set_count, parameter_sets_json, created_at \
         FROM optimization_runs WHERE id = ?1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(OptimizationRunRow::try_from).transpose()
}

// ─── Raw row + conversion ───────────────────────────────────────────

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
    parameter_set_count: i64,
    parameter_sets_json: String,
    created_at: String,
}

impl TryFrom<RawRow> for OptimizationRunRow {
    type Error = RepositoryError;

    fn try_from(r: RawRow) -> Result<Self, Self::Error> {
        Ok(OptimizationRunRow {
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
            symbol: r.symbol,
            period_label: r.period_label,
            period_start: parse_naive_datetime(&r.period_start)?,
            period_end: parse_naive_datetime(&r.period_end)?,
            parameter_set_count: r.parameter_set_count as u32,
            parameter_sets_json: r.parameter_sets_json,
            created_at: parse_created_at(&r.created_at)?,
        })
    }
}
