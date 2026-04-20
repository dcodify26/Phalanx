//! Ingest IPC surface (Plan 01-03).
//!
//! Four commands the Plan 01-04 Lab UI consumes:
//!
//!   * `ingest_report(file_path)` — parse + persist one .htm. Emits
//!     `phalanx://ingest-progress` events at every stage transition so
//!     the UI can render a progress indicator for files >5 MB.
//!   * `list_recent_runs(limit?)` — leaderboard data. Returns a slim
//!     `BacktestRunSummary` per row; the trade list + equity curve stay
//!     server-side until the user opens detail.
//!   * `get_run(id)` — full `BacktestRunDetail` for the report-detail
//!     view, including the trade list + equity curve.
//!   * `get_modelling_quality_floor()` — INGEST-10 floor surfaced as a
//!     plain `f64` so the UI badge logic stays cheap.
//!
//! Bindings layer note: tauri-specta v2.0.0-rc.24 emits typed payloads
//! through `commands.*` automatically — IngestProgress is reachable in
//! TS via the IngestOutcome surface (which references it transitively
//! through the service module's `pub` re-export). The frontend
//! subscribes to events with `listen('phalanx://ingest-progress', ...)`
//! and types the payload manually using the IngestProgress export. Full
//! typed events via tauri-specta's `mount_events` channel is a
//! Phase 4+ refinement once payload shapes settle.

use std::path::PathBuf;

use tauri::{AppHandle, State};

use crate::app_state::AppState;
use crate::error::AppError;
use crate::services::ingest::{IngestOutcome, IngestProgress};

// Re-export StoredKind so consumers can import it alongside the
// command surface; IngestOutcome's discriminant carries it transitively
// in the bindings already, but a direct import is more ergonomic.
#[allow(unused_imports)]
pub use crate::services::ingest::StoredKind;

// ─── Read-side payload types ────────────────────────────────────────

/// Slim per-row payload for the Lab leaderboard (Plan 01-04). Decimal
/// fields are wire-serialised as strings (per the workspace
/// `rust_decimal/serde-str` feature) so JSON precision survives.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct BacktestRunSummary {
    pub id: String,
    pub source_path: String,
    pub broker_label: String,
    pub symbol: String,
    pub period_label: String,
    pub modelling_quality_pct: f64,
    /// `Decimal` rendered via `Decimal::to_string()`. The frontend
    /// parses to a number for display formatting; precision math stays
    /// server-side.
    pub total_net_profit: String,
    pub total_trades: u32,
    pub maximal_drawdown_pct: f64,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Full payload for the report-detail view (Plan 01-04). Carries the
/// summary fields used on the leaderboard PLUS the trade list +
/// reconstructed equity curve, both fully reconstructed from the
/// JSON-blob columns in `backtest_runs`.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct BacktestRunDetail {
    pub summary: BacktestRunSummary,
    pub locale: phalanx_domain::backtest::Locale,
    pub mt4_build: Option<u32>,
    pub encoding: String,
    pub period_start: chrono::NaiveDateTime,
    pub period_end: chrono::NaiveDateTime,
    /// Decimal-as-string for JSON precision.
    pub initial_deposit: String,
    pub gross_profit: String,
    pub gross_loss: String,
    pub profit_factor: Option<String>,
    pub expected_payoff: Option<String>,
    pub absolute_drawdown: String,
    pub maximal_drawdown_abs: String,
    pub relative_drawdown_pct: f64,
    pub relative_drawdown_abs: String,
    pub sharpe_ratio: Option<String>,
    pub spread_label: String,
    pub trades: Vec<phalanx_domain::backtest::Trade>,
    pub equity_points: Vec<phalanx_domain::backtest::EquityPoint>,
}

// ─── Commands ────────────────────────────────────────────────────────

/// IPC: parse + persist a Strategy Tester `.htm`. Emits
/// `phalanx://ingest-progress` events at each stage transition. Returns
/// the new row's ID (or the existing row's ID if dedup'd by source
/// hash).
///
/// After a successful `Stored { kind: Single }` outcome, fires eager
/// scoring off the ingest critical path via `scoring::spawn_score_after_ingest`.
/// Optimization runs are not scored (no equity curve).
#[tauri::command]
#[specta::specta]
pub async fn ingest_report(
    state: State<'_, AppState>,
    app: AppHandle,
    file_path: String,
) -> Result<IngestOutcome, AppError> {
    let path = PathBuf::from(&file_path);
    let outcome = crate::services::ingest::run(&state.db, &app, &path).await?;

    // Eager scoring — fire-and-forget, off the ingest critical path.
    // Only Single backtests have an equity curve to score.
    if let IngestOutcome::Stored { ref id, kind: StoredKind::Single } = outcome {
        crate::services::scoring::spawn_score_after_ingest(
            &app,
            state.db.clone(),
            state.config.clone(),
            state.scoring_semaphore.clone(),
            id.clone(),
        );
    }

    Ok(outcome)
}

/// IPC: list the N most recent backtest runs (excluding optimization
/// runs and soft-deleted rows). `limit` defaults to 50, clamped to
/// `[1, 500]`. Returns the slim summary shape; the UI fetches full
/// detail via `get_run` on row click.
#[tauri::command]
#[specta::specta]
pub async fn list_recent_runs(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> Result<Vec<BacktestRunSummary>, AppError> {
    let limit = limit.unwrap_or(50).clamp(1, 500);
    let rows = phalanx_repository::backtest_runs::list_recent(&state.db, limit).await?;
    Ok(rows.into_iter().map(row_to_summary).collect())
}

/// IPC: full detail for one backtest run by id. Returns `None` if the
/// id is unknown OR the row was soft-deleted.
#[tauri::command]
#[specta::specta]
pub async fn get_run(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<BacktestRunDetail>, AppError> {
    let row = phalanx_repository::backtest_runs::get_by_id(&state.db, &id).await?;
    Ok(row.map(row_to_detail))
}

/// IPC: read the configured modelling-quality floor (per INGEST-10).
/// The Lab UI uses this to render a "Lab-only" badge on rows with
/// `modelling_quality_pct < floor`. Phase 2's Tournament-mode
/// submission gate will reject below-floor reports outright.
#[tauri::command]
#[specta::specta]
pub async fn get_modelling_quality_floor(
    state: State<'_, AppState>,
) -> Result<f64, AppError> {
    Ok(state.config.tournament.modelling_quality_floor_pct)
}

/// Type-marker carrier for the `phalanx://ingest-progress` event
/// payload. specta only emits types that appear in a command's
/// argument or return type; this command's return type forces
/// `IngestProgress` into the generated `bindings.ts` so the frontend
/// can `listen<IngestProgress>('phalanx://ingest-progress', ...)`
/// without redefining the discriminated union.
///
/// Implementation returns `None` — the actual progress payloads are
/// emitted by `services::ingest::run` via `app.emit(...)`. The
/// frontend should never call this command in production code; it
/// exists purely for type binding generation.
#[tauri::command]
#[specta::specta]
pub async fn _ingest_progress_type_marker() -> Result<Option<IngestProgress>, AppError> {
    Ok(None)
}

// ─── Row -> payload converters ──────────────────────────────────────

fn row_to_summary(row: phalanx_repository::backtest_runs::BacktestRunRow) -> BacktestRunSummary {
    BacktestRunSummary {
        id: row.id,
        source_path: row.source_path,
        broker_label: row.broker_label.raw,
        symbol: row.header.symbol.clone(),
        period_label: row.header.period_label.clone(),
        modelling_quality_pct: row.header.modelling_quality_pct,
        total_net_profit: row.header.total_net_profit.to_string(),
        total_trades: row.header.total_trades,
        maximal_drawdown_pct: row.header.maximal_drawdown_pct,
        created_at: row.created_at,
    }
}

fn row_to_detail(row: phalanx_repository::backtest_runs::BacktestRunRow) -> BacktestRunDetail {
    let header = row.header.clone();
    let summary = BacktestRunSummary {
        id: row.id.clone(),
        source_path: row.source_path.clone(),
        broker_label: row.broker_label.raw.clone(),
        symbol: header.symbol.clone(),
        period_label: header.period_label.clone(),
        modelling_quality_pct: header.modelling_quality_pct,
        total_net_profit: header.total_net_profit.to_string(),
        total_trades: header.total_trades,
        maximal_drawdown_pct: header.maximal_drawdown_pct,
        created_at: row.created_at,
    };
    BacktestRunDetail {
        summary,
        locale: row.locale,
        mt4_build: row.mt4_build,
        encoding: row.encoding,
        period_start: header.period_start,
        period_end: header.period_end,
        initial_deposit: header.initial_deposit.to_string(),
        gross_profit: header.gross_profit.to_string(),
        gross_loss: header.gross_loss.to_string(),
        profit_factor: header.profit_factor.map(|d| d.to_string()),
        expected_payoff: header.expected_payoff.map(|d| d.to_string()),
        absolute_drawdown: header.absolute_drawdown.to_string(),
        maximal_drawdown_abs: header.maximal_drawdown_abs.to_string(),
        relative_drawdown_pct: header.relative_drawdown_pct,
        relative_drawdown_abs: header.relative_drawdown_abs.to_string(),
        sharpe_ratio: header.sharpe_ratio.map(|d| d.to_string()),
        spread_label: header.spread_label,
        trades: row.trades,
        equity_points: row.equity_points,
    }
}
