//! MT4 manual file-picker fallback command (Plan 05 / ONBOARD-01).
//!
//! The assisted scan ([`super::onboarding::scan_mt4_installs`]) covers
//! the well-known install locations. When a user's MT4 lives somewhere
//! unexpected (e.g., `D:/Trading/MT4/`), they click "Browse..." in the
//! wizard, which opens a directory picker via `tauri-plugin-dialog`.
//!
//! Phase 0 keeps this command thin — the dialog itself is opened from
//! the frontend via `@tauri-apps/plugin-dialog`'s `open({ directory:
//! true })`. We expose [`inspect_mt4_path`] so the frontend can ask
//! the backend to inspect a manually-picked directory and surface a
//! `Mt4InstallCandidate` that the user can then confirm via the
//! standard `confirm_mt4_paths` flow.

use phalanx_domain::Mt4InstallCandidate;

use crate::error::AppError;

/// Inspect a user-picked directory and return a [`Mt4InstallCandidate`]
/// describing what we found. Returns `Err` only when the directory
/// fails the same minimum bar as the assisted scan (no terminal.exe
/// AND no Experts/ folder) — that's a strong signal the user picked
/// something other than an MT4 install.
#[tauri::command]
#[specta::specta]
pub async fn inspect_mt4_path(path: String) -> Result<Mt4InstallCandidate, AppError> {
    let p = std::path::Path::new(&path);
    if !p.is_dir() {
        return Err(AppError::Mt4PathInvalid(format!(
            "'{}' is not a directory",
            path
        )));
    }
    crate::services::mt4_discovery::inspect_install_pub(p).ok_or_else(|| {
        AppError::Mt4PathInvalid(format!(
            "'{}' does not look like an MT4 install (no terminal.exe and no Experts/)",
            path
        ))
    })
}
