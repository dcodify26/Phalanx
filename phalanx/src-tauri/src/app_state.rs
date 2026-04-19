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

use sqlx::SqlitePool;
use tracing_appender::non_blocking::WorkerGuard;

use crate::config::Config;

pub struct AppState {
    /// SQLite connection pool — every command that touches the DB
    /// borrows a connection from here.
    pub db: SqlitePool,
    /// Layered config (defaults → TOML → env). Read-only after load.
    pub config: Config,
    /// Lives for the app's lifetime so the non-blocking log writer
    /// can flush. Never read; never drop early.
    pub _log_guard: WorkerGuard,
}
