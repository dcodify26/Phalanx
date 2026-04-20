//! Application-wide state injected into Tauri command handlers via
//! `tauri::State<'_, AppState>`.
//!
//! Constructed once in the `setup` hook AFTER:
//!   1. `services::storage_safety::default_storage_dir(app)?`
//!   2. `logging::init(&app_data_dir)?` — returns the WorkerGuard
//!   3. `phalanx_repository::init_database(&storage_dir).await?`
//!   4. `config::Config::load(&app_config_dir)?`
//!
//! The `_log_guard` field is intentionally `_`-prefixed: it's never
//! read after construction, but DROPPING it would shut down the
//! non-blocking log writer mid-app-life. Holding it inside `AppState`
//! ties its lifetime to the Tauri-managed state, which lives until the
//! app exits.

use std::sync::Arc;

use phalanx_methodology::MethodologyRegistry;
use phalanx_repository::MagicAllocator;
use sqlx::SqlitePool;
use tera::Tera;
use tokio::sync::Semaphore;
use tracing_appender::non_blocking::WorkerGuard;

use crate::config::Config;

pub struct AppState {
    /// SQLite connection pool — every command that touches the DB
    /// borrows a connection from here.
    pub db: SqlitePool,
    /// Layered config (defaults → TOML → env). Read-only after load.
    pub config: Config,
    /// Methodology registry — loaded once at startup, reloaded on save
    /// via `services::methodology::save_methodology`. Wrapped in `Arc`
    /// so the registry can outlive AppState if it ever needs to be
    /// captured by a long-running task. Plan 02-01 Task 3.
    pub registry: Arc<MethodologyRegistry>,
    /// Bounded concurrency for eager scoring (Plan 02-02 Task 3).
    /// 4 permits — enough for a Phase 4 batch import without pinning all
    /// CPU threads. Wrapped in `Arc` so `spawn_score_after_ingest` can
    /// clone without cloning the whole AppState.
    pub scoring_semaphore: Arc<Semaphore>,
    // ── Phase 03 (Plan 03-04) ─────────────────────────────────────────
    /// Magic-number allocator backed by the `magic_numbers` SQLite table.
    /// Wrapped in `Arc` so it can be cloned into fire-and-forget revoke
    /// tasks (`tokio::spawn`) without holding AppState alive. Plan 03-04.
    pub magic_allocator: Arc<MagicAllocator>,
    /// Tera instance loaded from bundled `templates/mql4/*.tera` files.
    /// Built once at startup via `phalanx_mql4_gen::build_tera`. Wrapped
    /// in `Arc` for cheap cloning into async tasks. Plan 03-04.
    pub tera: Arc<Tera>,
    // ─────────────────────────────────────────────────────────────────────
    /// Lives for the app's lifetime so the non-blocking log writer
    /// can flush. Never read; never drop early.
    pub _log_guard: WorkerGuard,
}
