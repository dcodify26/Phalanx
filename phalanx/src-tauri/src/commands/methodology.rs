//! Methodology IPC surface (Plan 02-01 Task 3).
//!
//! Four typed Tauri commands consumed by the Plan 02-04 Methodology
//! Editor route:
//!
//!   * `list_methodologies()` — registry snapshot for the leaderboard /
//!     editor sidebar.
//!   * `get_methodology(id)` — one methodology by id; `Err(NotFound)` if
//!     the id is unknown.
//!   * `save_methodology(id, yaml_text)` — atomic temp+rename + schema
//!     validate + reload. Per-id mutex inside the service; concurrent
//!     saves of the same id serialise.
//!   * `validate_methodology_text(yaml_text)` — pure validation for the
//!     editor's "validate-as-you-type" flow; no I/O.
//!
//! Every error surfaces through the host's `AppError` (which serialises
//! as a String per the existing `Serialize` + `specta::Type` impl). The
//! frontend matches on substring for known reasons (e.g. JSON Pointer
//! paths in `MethodologyError::SchemaViolation`) the same way the Lab
//! module's `classifyIngestError` does.
//!
//! tauri-specta auto-derives the typed `Methodology` payload through the
//! crate's `specta::Type` derive (added in Plan 02-01 Task 1).

use phalanx_methodology::Methodology;
use tauri::State;

use crate::app_state::AppState;
use crate::error::AppError;

/// IPC: list every methodology currently in the registry, sorted by id.
#[tauri::command]
#[specta::specta]
pub async fn list_methodologies(
    state: State<'_, AppState>,
) -> Result<Vec<Methodology>, AppError> {
    Ok(crate::services::methodology::list_methodologies(&state).await)
}

/// IPC: fetch one methodology by id. `Err` if no methodology with that
/// id is currently loaded.
#[tauri::command]
#[specta::specta]
pub async fn get_methodology(
    state: State<'_, AppState>,
    id: String,
) -> Result<Methodology, AppError> {
    crate::services::methodology::get_methodology(&state, &id).await
}

/// IPC: save (create-or-overwrite) a methodology by id. Atomic write
/// (temp + sync_all + rename) + schema validation + registry reload.
/// Per-id mutex inside the service so concurrent saves of the same id
/// serialise. Returns the parsed Methodology so the editor can refresh
/// its view without a follow-up `get` call.
#[tauri::command]
#[specta::specta]
pub async fn save_methodology(
    state: State<'_, AppState>,
    id: String,
    yaml_text: String,
) -> Result<Methodology, AppError> {
    crate::services::methodology::save_methodology(&state, &id, &yaml_text).await
}

/// IPC: validate a YAML methodology text against the FROZEN schema
/// without touching disk. For the editor's "validate-as-you-type" flow.
/// Returns the parsed Methodology on success; the SchemaViolation error
/// carries pre-formatted "at <json-pointer>: <reason>" strings the
/// editor can surface inline.
#[tauri::command]
#[specta::specta]
pub async fn validate_methodology_text(
    state: State<'_, AppState>,
    yaml_text: String,
) -> Result<Methodology, AppError> {
    crate::services::methodology::validate_methodology_text(&state, &yaml_text)
}
