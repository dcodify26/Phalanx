//! MQL4 Expert Advisor generation service.
//!
//! **GEN-09 SUPERSEDED:** Phalanx writes the `.mq4` to MT4/Experts/; the user
//! compiles via their existing Python-based MQL4 pipeline. Phalanx never
//! invokes `metaeditor.exe`. See:
//! `.planning/compliance/metaeditor-eula-review.md` (status: N/A — SUPERSEDED 2026-04-20).
//!
//! ## Orchestration
//!
//! 1. `generate_preview` — allocates a magic number, renders the MQL4 via
//!    `phalanx_mql4_gen::render`, runs the defense-in-depth re-lint, and
//!    returns a `GeneratePreview` struct for the confirm modal. NO file is
//!    written at this stage.
//! 2. `generate_confirm` — takes an already-rendered `GeneratePreview` and
//!    writes the file atomically (tempfile + sync_all + rename, reusing
//!    `phalanx_methodology::save_atomic`), then inserts one row into `ea_files`.
//! 3. `generate_cancel` — revokes the pre-allocated magic (soft-delete).
//!
//! ## Magic lifecycle
//!
//! Magic is allocated in `generate_preview` BEFORE render (so the confirm modal
//! can display it). If the user cancels → `generate_cancel(magic)`. If render
//! or lint fails → fire-and-forget revoke via `tokio::spawn` then propagate Err.
//!
//! ## Path-traversal guard
//!
//! `generate_preview` canonicalises the target path and asserts it is a child
//! of `experts_dir`. Non-child paths are rejected with `AppError::Generator`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use phalanx_mql4_gen::{
    compute_trader_spec_fingerprint, render, EaMetadata, RenderContext, TraderSpec,
};
use phalanx_repository::{insert_ea_file, EaFileInput, MagicAllocator};
use serde::{Deserialize, Serialize};

use crate::app_state::AppState;
use crate::error::AppError;

// ── Constants ────────────────────────────────────────────────────────────────

/// MT4 build version this generator targets. Emitted into every EA header
/// for forensic correlation when MT4 is upgraded.
const MT4_BUILD_TARGET: u32 = 1380;

// ── Output type ──────────────────────────────────────────────────────────────

/// Preview result returned by `generate_preview` and passed to the confirm
/// modal. The magic is already allocated; the user either confirms (write)
/// or cancels (revoke).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct GeneratePreview {
    /// Absolute, canonicalised target path (e.g. `C:\...\MT4\Experts\EA_Alice_donchian-breakout-baseline.mq4`).
    pub absolute_write_path: String,
    /// Pre-allocated magic number. Shown in the confirm modal.
    pub magic_number: i64,
    /// Byte count of `rendered_mql4`. Shown in the confirm modal.
    pub write_size_bytes: i64,
    /// Full rendered MQL4 source, including the Compliance metadata header.
    pub rendered_mql4: String,
    /// SHA-256 fingerprint of the `TraderSpec`.
    pub fingerprint: String,
}

// ── Service functions ─────────────────────────────────────────────────────────

/// Allocate a magic number, render the MQL4, run the defense-in-depth lint,
/// and return a preview struct. **No file is written.**
///
/// On any error after magic allocation, the magic is revoked via a
/// fire-and-forget `tokio::spawn` so the next generate attempt advances past
/// the failed slot.
pub async fn generate_preview(
    state: &AppState,
    trader_id: String,
    trader_name: String,
    methodology_id: String,
    param_values: BTreeMap<String, serde_json::Value>,
) -> Result<GeneratePreview, AppError> {
    // Load methodology from registry.
    let methodology = state
        .registry
        .get(&methodology_id)
        .await
        .ok_or_else(|| {
            AppError::Generator(format!("methodology not found: {methodology_id}"))
        })?;

    // Resolve the MT4 experts directory from persisted settings.
    let settings = phalanx_repository::settings::load(&state.db).await?;
    let experts_dir_str = settings.mt4_experts_dir.ok_or_else(|| {
        AppError::Generator(
            "MT4 experts dir not set — complete onboarding first".to_string(),
        )
    })?;
    let experts_dir = PathBuf::from(&experts_dir_str);

    // Build target filename (sanitise trader name + methodology slug to
    // alphanumeric + hyphen + underscore — matches CONTEXT.md flat path rule).
    let safe_trader = sanitize_filename(&trader_name);
    let safe_slug = sanitize_filename(&methodology.id);
    let ea_filename = format!("EA_{safe_trader}_{safe_slug}.mq4");
    let absolute_path = experts_dir.join(&ea_filename);

    // Path-traversal guard (Security Engineer mandate).
    // `canonicalize` may fail if the file doesn't exist yet (likely); in that
    // case we canonicalize the parent dir and re-join the filename.
    let canonical = if experts_dir.exists() {
        // Canonicalise the experts_dir (which exists), then re-join the filename.
        let canon_dir = experts_dir.canonicalize().unwrap_or_else(|_| experts_dir.clone());
        canon_dir.join(&ea_filename)
    } else {
        absolute_path.clone()
    };

    if !canonical.starts_with(&experts_dir) {
        // Strictly verify that the joined path hasn't escaped the parent via `..`
        // in the trader_name or methodology_id. The sanitize_filename call above
        // should have already stripped `..` components, but belt-and-suspenders.
        let canon_experts = experts_dir
            .canonicalize()
            .unwrap_or_else(|_| experts_dir.clone());
        if !canonical.starts_with(&canon_experts) {
            return Err(AppError::Generator(
                "path traversal rejected: target path is outside MT4/Experts/".to_string(),
            ));
        }
    }

    // Allocate magic number BEFORE render (so the confirm modal can show it).
    let magic = state
        .magic_allocator
        .claim(&trader_id, &methodology_id, &ea_filename)
        .await?;

    // Build RenderContext.
    let trader_spec = TraderSpec {
        trader_id: trader_id.clone(),
        trader_name: trader_name.clone(),
        param_values,
    };
    let fingerprint = compute_trader_spec_fingerprint(&trader_spec);

    let metadata = EaMetadata {
        methodology_id: methodology.id.clone(),
        methodology_version: methodology.schema_version,
        trader_spec_fingerprint: fingerprint.clone(),
        generator_version: env!("CARGO_PKG_VERSION").to_string(),
        scoring_formula_version: phalanx_scoring::SCORING_FORMULA_VERSION,
        disclaimer_version: phalanx_domain::DISCLAIMER_VERSION,
        mt4_build_target: MT4_BUILD_TARGET,
        generated_at: chrono::Utc::now().to_rfc3339(),
        magic_number: magic,
    };

    let ctx = RenderContext {
        methodology: methodology.clone(),
        trader_spec,
        metadata,
    };

    // Render — on failure, revoke magic and propagate error.
    let rendered = match render(&state.tera, &ctx) {
        Ok(r) => r,
        Err(e) => {
            revoke_async(state.magic_allocator.clone(), magic);
            return Err(AppError::Generator(e.to_string()));
        }
    };

    // Defense-in-depth re-lint: the CI lint step already ran on the checked-in
    // .tera files. This re-run catches dirty-working-copy CI bypass scenarios.
    // Per CONTEXT.md the enforcement point is CI-only; this is a cheap host-side
    // sanity check, NOT the primary enforcement mechanism.
    let findings = phalanx_mql4_lint::lint_template(&rendered, &absolute_path);
    if !findings.is_empty() {
        revoke_async(state.magic_allocator.clone(), magic);
        return Err(AppError::Lint(format!(
            "{} finding(s) in rendered EA: {}",
            findings.len(),
            findings
                .iter()
                .map(|f| format!("[{}] {}", f.rule_id, f.message))
                .collect::<Vec<_>>()
                .join("; ")
        )));
    }

    let write_size = rendered.len() as i64;

    Ok(GeneratePreview {
        absolute_write_path: absolute_path.to_string_lossy().into_owned(),
        magic_number: magic,
        write_size_bytes: write_size,
        rendered_mql4: rendered,
        fingerprint,
    })
}

/// Atomically write the pre-rendered EA to disk and insert one `ea_files` row.
///
/// Returns the UUIDv7 row id of the newly-inserted `ea_files` row.
pub async fn generate_confirm(
    state: &AppState,
    preview: GeneratePreview,
    trader_id: String,
    methodology_id: String,
    ea_filename: String,
) -> Result<String, AppError> {
    let target = PathBuf::from(&preview.absolute_write_path);

    // Ensure the parent directory exists (it should — onboarding validated it,
    // but the target dir might have been moved after onboarding).
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Atomic write: tempfile + sync_all + rename (reuses phalanx-methodology
    // save_atomic pattern — Plan 02-01 locked this as the canonical atomic write).
    phalanx_methodology::save_atomic(&target, preview.rendered_mql4.as_bytes())?;

    // Soft-delete any existing active ea_files row for this write_path so that
    // the partial UNIQUE index (WHERE deleted_at IS NULL) doesn't conflict with
    // the new insert. This is the "overwrite" semantic for the audit table —
    // the old row is preserved (soft-deleted) for history; the new row is
    // the active one.
    phalanx_repository::soft_delete_ea_file_by_path(&state.db, &preview.absolute_write_path)
        .await?;

    // Audit row — one row per successful write.
    let id = uuid::Uuid::now_v7().to_string();
    insert_ea_file(
        &state.db,
        &EaFileInput {
            id: &id,
            magic_number: preview.magic_number,
            trader_id: &trader_id,
            methodology_id: &methodology_id,
            ea_filename: &ea_filename,
            write_path: &preview.absolute_write_path,
            write_size_bytes: preview.write_size_bytes,
            generator_version: env!("CARGO_PKG_VERSION"),
        },
    )
    .await?;

    tracing::info!(
        ea_filename = %ea_filename,
        magic_number = preview.magic_number,
        write_path = %preview.absolute_write_path,
        write_size_bytes = preview.write_size_bytes,
        "EA written successfully"
    );

    Ok(id)
}

/// Revoke a pre-allocated magic number (Cancel path). The cancelled slot is
/// never reused — next generate will allocate MAX(magic)+1.
pub async fn generate_cancel(state: &AppState, magic: i64) -> Result<(), AppError> {
    state.magic_allocator.revoke(magic).await?;
    Ok(())
}

// ── Helpers ──────────────────────────────────────────────────────────────────

/// Fire-and-forget revoke on render/lint failure. The error is already
/// returned to the caller; this is cleanup that must not block the error path.
fn revoke_async(allocator: Arc<MagicAllocator>, magic: i64) {
    tokio::spawn(async move {
        if let Err(e) = allocator.revoke(magic).await {
            tracing::warn!(
                magic,
                error = %e,
                "fire-and-forget magic revoke failed (allocation leak possible)"
            );
        }
    });
}

/// Sanitize a string to be safe as a filesystem filename component.
/// Keeps alphanumeric characters, hyphens, and underscores; replaces
/// everything else (including `/`, `\`, `..`, `:`, etc.) with `_`.
///
/// MUST match the TypeScript `sanitize` function in `GenerateView.tsx`
/// exactly so the filename shown in the confirm modal equals the file
/// actually written. Both strip to `[a-zA-Z0-9\-_]`.
pub fn sanitize_filename(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}
