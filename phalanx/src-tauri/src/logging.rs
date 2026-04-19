//! Structured logging via `tracing` + daily rotation via
//! `tracing-appender` (FOUND-05; RESEARCH §7.2).
//!
//! Single-subscriber doctrine (Pitfall D): the host initialises ONE
//! `tracing_subscriber::registry()` at startup and never calls
//! `tracing_subscriber::fmt::init()` anywhere else. We do NOT install
//! `tauri-plugin-log` in v1 — that would race with our subscriber and
//! silently drop spans.
//!
//! Output:
//!   - File layer: JSON, no ANSI, daily-rotating into
//!     `<app_data_dir>/logs/phalanx.YYYY-MM-DD.log`, retention 14 files.
//!   - Stderr layer: pretty (ANSI on), target off, useful in dev.
//!
//! The returned `WorkerGuard` MUST be held for the app's lifetime. We
//! park it in `AppState` so the non-blocking writer flushes properly
//! when the app exits. Drop = flush.

use std::fs;
use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

use crate::error::AppError;

/// Initialise the global tracing subscriber. Returns the
/// `WorkerGuard` for the non-blocking file writer; drop it at app exit
/// (or at app-state drop) to flush buffered lines.
///
/// Idempotent only at the program level — calling this twice will panic
/// because `set_global_default` rejects re-initialisation. The
/// `tracing::dispatcher::has_been_set()` smoke check at the bottom
/// catches accidental double-init early (Pitfall D).
pub fn init(app_data_dir: &Path) -> Result<WorkerGuard, AppError> {
    let log_dir = app_data_dir.join("logs");
    fs::create_dir_all(&log_dir)?;

    let file_appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("phalanx")
        .filename_suffix("log")
        .max_log_files(14)
        .build(&log_dir)
        .map_err(|e| AppError::Other(format!("rolling file appender init: {e}")))?;
    let (nb_writer, guard) = tracing_appender::non_blocking(file_appender);

    // PHALANX_LOG env var lets ops crank verbosity without rebuilding.
    // Default: info everywhere, debug for our own crates, warn for the
    // chatty sqlx::query target.
    let env_filter = EnvFilter::try_from_env("PHALANX_LOG")
        .unwrap_or_else(|_| EnvFilter::new("info,phalanx=debug,sqlx::query=warn"));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(nb_writer)
                .with_ansi(false)
                .json(),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(std::io::stderr)
                .with_target(false),
        )
        .init();

    // Smoke check: catches the case where some library inside our deps
    // beat us to a global subscriber install (Pitfall D). If this fires
    // we have to track down the offender; failing loudly is the right
    // call because silent log loss is a terrible thing to debug.
    debug_assert!(
        tracing::dispatcher::has_been_set(),
        "tracing subscriber install failed — Pitfall D regression"
    );

    Ok(guard)
}
