//! Methodology service — orchestrates the registry from the host crate's
//! AppState into the typed Tauri commands in `commands::methodology`.
//!
//! Plan 02-01 Task 3 (Phase 2 wave 1).
//!
//! ## Save flow (METHOD-04 + METHOD-06)
//!
//! Per RESEARCH §"Code Examples" Example 4 + §Pitfall 7 — every save
//! goes through:
//!
//!   1. `let _g = state.registry.save_lock_for(id).lock().await;` — per-id
//!      mutex serialises concurrent saves of the SAME methodology.
//!      Saves of DIFFERENT methodologies proceed in parallel.
//!   2. Validate the YAML body against the FROZEN schema. The validator
//!      is the same compiled instance used at startup — no recompile per
//!      keystroke.
//!   3. Cross-check: the `id:` field in the YAML body MUST equal the
//!      route `id` argument. Otherwise the editor could rename a
//!      methodology by editing the body, which would shadow the original
//!      file and create a duplicate.
//!   4. Write atomically via `editor::save_atomic` (temp + sync_all +
//!      rename). This is the "no half-written file on disk" contract.
//!   5. `state.registry.reload().await` — re-walks the directory + swaps
//!      the inner map. The just-saved methodology is immediately visible
//!      to subsequent `list` / `get` calls.
//!
//! `validate_methodology_text` is a no-I/O variant for the editor's
//! "validate-as-you-type" flow.

use phalanx_methodology::{Methodology, MethodologyError};

use crate::app_state::AppState;
use crate::error::AppError;

/// All methodologies currently in the registry, sorted by id.
pub async fn list_methodologies(state: &AppState) -> Vec<Methodology> {
    state.registry.list().await
}

/// One methodology by id; `Err(NotFound)` if the id is unknown.
pub async fn get_methodology(state: &AppState, id: &str) -> Result<Methodology, AppError> {
    state
        .registry
        .get(id)
        .await
        .ok_or_else(|| AppError::Methodology(Box::new(MethodologyError::NotFound(id.to_string()))))
}

/// Save (create-or-overwrite) a methodology by id.
///
/// Returns the parsed `Methodology` on success — saves the editor a
/// round-trip to fetch the canonical view.
pub async fn save_methodology(
    state: &AppState,
    id: &str,
    yaml_text: &str,
) -> Result<Methodology, AppError> {
    // Per-id mutex — serialises concurrent saves of the same id.
    let lock = state.registry.save_lock_for(id);
    let _guard = lock.lock().await;

    // Stage 1 — validate against the FROZEN schema. Any error short-
    // circuits before we touch disk.
    let methodology = state.registry.validator().validate(yaml_text)?;

    // Stage 2 — id mismatch defense. The route id (which file we're
    // about to write) MUST equal the id declared in the YAML body.
    if methodology.id != id {
        return Err(AppError::Methodology(Box::new(
            MethodologyError::IdMismatch {
                url_id: id.to_string(),
                file_id: methodology.id.clone(),
            },
        )));
    }

    // Stage 3 — atomic write. tempfile + sync_all + rename.
    let target = state.registry.path_for(id);
    phalanx_methodology::save_atomic(&target, yaml_text.as_bytes())?;

    // Stage 4 — reload the registry so subsequent list/get calls see
    // the just-saved methodology.
    state.registry.reload().await?;

    Ok(methodology)
}

/// Pure validation — no I/O, no lock. For the editor's "validate-as-
/// you-type" flow without committing to disk.
pub fn validate_methodology_text(
    state: &AppState,
    yaml_text: &str,
) -> Result<Methodology, AppError> {
    Ok(state.registry.validator().validate(yaml_text)?)
}
