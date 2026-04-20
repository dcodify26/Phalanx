//! Tournament IPC command surface.
//!
//! Plan 02-03 Task 3 — overwrites the Plan 02-01 placeholder.
//!
//! Five typed Tauri commands (TOURN-01..10):
//!   - `create_season`       — create a new tournament season
//!   - `list_seasons`        — list all seasons with derived current phase
//!   - `get_season_state`    — full season state with recent transitions + audit
//!   - `advance_season`      — advance season to the next phase (event-sourced)
//!   - `submit_to_tournament`— run the full gate + score pipeline for a backtest run
//!
//! All commands delegate to `services::tournament`. The command layer is
//! intentionally thin — parameter destructuring + state extraction only.

use tauri::State;

use phalanx_tournament::season::AdvanceIntent;

use crate::{
    app_state::AppState,
    error::AppError,
    services::tournament::{
        self, CreateSeasonRequest, SeasonStateView, SeasonView, TournamentSubmissionOutcome,
    },
};

/// Create a new tournament season.
///
/// Returns the new season's UUID string.
#[tauri::command]
#[specta::specta]
pub async fn create_season(
    state: State<'_, AppState>,
    request: CreateSeasonRequest,
) -> Result<String, AppError> {
    tournament::create_season(&state.db, request).await
}

/// List all non-deleted tournament seasons.
///
/// Each item in the returned vec includes the derived `current_phase`
/// (computed by folding `season_transitions` — not stored directly).
#[tauri::command]
#[specta::specta]
pub async fn list_seasons(
    state: State<'_, AppState>,
) -> Result<Vec<SeasonView>, AppError> {
    tournament::list_seasons(&state.db).await
}

/// Fetch the full state for one season.
///
/// Returns the season metadata, derived current phase, the last 50
/// transitions (oldest-first for timeline display), and the last 50
/// audit rows (newest-first).
#[tauri::command]
#[specta::specta]
pub async fn get_season_state(
    state: State<'_, AppState>,
    season_id: String,
) -> Result<SeasonStateView, AppError> {
    tournament::get_season_state(&state.db, &season_id).await
}

/// Advance a season to the next phase.
///
/// `intent` must be a valid `AdvanceIntent` for the current phase;
/// invalid transitions return an `AppError::Tournament` with a message
/// that names the `(from, intent)` pair.
///
/// On success, returns the new `SeasonPhase`. A transition row + an
/// audit row are written atomically.
#[tauri::command]
#[specta::specta]
pub async fn advance_season(
    state: State<'_, AppState>,
    season_id: String,
    intent: AdvanceIntent,
    actor: String,
    notes: Option<String>,
) -> Result<phalanx_tournament::season::SeasonPhase, AppError> {
    tournament::advance_season(&state.db, season_id, intent, actor, notes).await
}

/// Submit a backtest run to a tournament season.
///
/// Runs the full gate pipeline:
///   1. Modelling quality ≥ floor
///   2. Spread > 0
///   3. ≥ 200 round-trip trades
///   4. Structural risk filter pass (martingale / grid / asymmetric payoff)
///   5. Symbol in season's locked set
///   6. Free-parameter cap (≤ 5 unless `free_parameter_override = true`)
///   7. Sensitivity holds (Phase 2 always passes; Phase 4 wires real check)
///
/// Returns `TournamentSubmissionOutcome::Accepted { final_score }` on pass,
/// or `TournamentSubmissionOutcome::Rejected { rejections }` with ALL
/// gate failures collected (not first-fail).
#[tauri::command]
#[specta::specta]
pub async fn submit_to_tournament(
    state: State<'_, AppState>,
    run_id: String,
    season_id: String,
    methodology_id: String,
    free_parameter_override: bool,
) -> Result<TournamentSubmissionOutcome, AppError> {
    tournament::submit_to_tournament(
        &state.db,
        &state.registry,
        run_id,
        season_id,
        methodology_id,
        free_parameter_override,
    )
    .await
}
