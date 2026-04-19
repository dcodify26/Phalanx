//! Disclaimer text + version surface (Plan 05 / COMPL-01).
//!
//! Plan 04 shipped `DISCLAIMER_TEXT` (loaded via `include_str!` from
//! `phalanx/resources/disclaimer/v1.md`) + `DISCLAIMER_VERSION` (i32 = 1).
//! Plan 05's frontend modal renders the text and persists the
//! acknowledgement via `acknowledge_disclaimer` (in `commands/onboarding.rs`).
//!
//! This module exposes the text + version as typed-IPC commands so the
//! frontend doesn't have to embed the markdown in the JS bundle (which
//! would require either a build-step `?raw` import or hand-duplication
//! that drifts from the canonical resource).

use phalanx_domain::{DISCLAIMER_TEXT, DISCLAIMER_VERSION};

use crate::error::AppError;

/// Return the canonical disclaimer markdown body. The frontend renders
/// this through its markdown viewer in [`DisclaimerGate`].
#[tauri::command]
#[specta::specta]
pub async fn get_disclaimer_text() -> Result<String, AppError> {
    Ok(DISCLAIMER_TEXT.to_string())
}

/// Return the current disclaimer version (the i32 constant, hand-bumped
/// by Compliance when a copy change is materially significant). The
/// frontend uses this to display the version in the modal and to detect
/// stale acknowledgements after an upgrade.
#[tauri::command]
#[specta::specta]
pub async fn get_disclaimer_version() -> Result<i32, AppError> {
    Ok(DISCLAIMER_VERSION)
}
