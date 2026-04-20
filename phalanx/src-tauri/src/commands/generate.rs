//! MQL4 Expert Advisor generation Tauri commands (Plan 03-04).
//!
//! Four typed IPC commands backed by `services::generate`:
//!
//!   * `generate_preview` — allocate magic + render + lint + return preview.
//!   * `generate_confirm` — atomic write + ea_files audit row insert.
//!   * `generate_cancel` — revoke pre-allocated magic (never-reclaim).
//!   * `run_magic_pre_scan` — on-demand re-scan of MT4/Experts/ for
//!     external magic numbers.
//!
//! All commands are thin wrappers. Business logic lives in `services::generate`
//! and `services::magic_pre_scan`.
//!
//! ## GEN-09 SUPERSEDED
//!
//! Phalanx writes the `.mq4`; the user compiles via their existing Python-based
//! MQL4 pipeline. Phalanx never invokes `metaeditor.exe`. The compliance record
//! is at `.planning/compliance/metaeditor-eula-review.md` (status: N/A — SUPERSEDED
//! 2026-04-20). See also the module-level doc comment on `services/generate.rs`.

use tauri::State;

use crate::app_state::AppState;
use crate::error::AppError;
use crate::services::generate::GeneratePreview;
use crate::services::magic_pre_scan::PreScanReport;

/// IPC: render an MQL4 preview and pre-allocate a magic number.
///
/// Returns a `GeneratePreview` with the absolute target path, magic number,
/// write size in bytes, and the full rendered MQL4 source. The confirm modal
/// displays these before the user clicks Write.
///
/// **No file is written at this stage.**
#[tauri::command]
#[specta::specta]
pub async fn generate_preview(
    state: State<'_, AppState>,
    trader_id: String,
    trader_name: String,
    methodology_id: String,
    // JSON string of `{ param_name: value }` overrides. Sent as a string from
    // the frontend (JSON.stringify) and parsed on the Rust side to avoid the
    // nested-serialize serde_json::Value IPC issue from Plan 02-01 (specta
    // emits a broken recursive Value type that TypeScript can't resolve).
    param_values_json: String,
) -> Result<GeneratePreview, AppError> {
    let values: std::collections::BTreeMap<String, serde_json::Value> =
        serde_json::from_str(&param_values_json)
            .map_err(|e| AppError::Generator(format!("invalid param_values_json: {e}")))?;
    crate::services::generate::generate_preview(&state, trader_id, trader_name, methodology_id, values).await
}

/// IPC: atomically write the pre-rendered EA to MT4/Experts/ and insert
/// an `ea_files` audit row. Returns the new row id (UUIDv7 string).
#[tauri::command]
#[specta::specta]
pub async fn generate_confirm(
    state: State<'_, AppState>,
    preview: GeneratePreview,
    trader_id: String,
    methodology_id: String,
    ea_filename: String,
) -> Result<String, AppError> {
    crate::services::generate::generate_confirm(
        &state,
        preview,
        trader_id,
        methodology_id,
        ea_filename,
    )
    .await
}

/// IPC: revoke a pre-allocated magic number (Cancel path). The cancelled
/// magic slot is soft-deleted and never reused — the next generate attempt
/// allocates MAX(magic)+1.
#[tauri::command]
#[specta::specta]
pub async fn generate_cancel(
    state: State<'_, AppState>,
    magic: i64,
) -> Result<(), AppError> {
    crate::services::generate::generate_cancel(&state, magic).await
}

/// IPC: on-demand re-scan of MT4/Experts/ for externally-authored EAs.
///
/// Extracts `magic = N` literals from every `.mq4` in the configured
/// MT4/Experts/ directory (hardened: 2 MiB limit, 500 ms timeout, symlink
/// refusal, malformed-tolerant) and reserves found values in the
/// `magic_numbers` table so the Phalanx allocator skips them.
///
/// Returns a `PreScanReport` summary. Idempotent — safe to call multiple times.
#[tauri::command]
#[specta::specta]
pub async fn run_magic_pre_scan(
    state: State<'_, AppState>,
) -> Result<PreScanReport, AppError> {
    let settings = phalanx_repository::settings::load(&state.db).await?;
    let experts_dir_str = settings.mt4_experts_dir.ok_or_else(|| {
        AppError::Generator(
            "MT4 experts dir not set — complete onboarding first".to_string(),
        )
    })?;
    let experts_dir = std::path::PathBuf::from(&experts_dir_str);
    crate::services::magic_pre_scan::pre_scan_external_magics(
        &experts_dir,
        &state.magic_allocator,
    )
    .await
    .map_err(AppError::Io)
}
