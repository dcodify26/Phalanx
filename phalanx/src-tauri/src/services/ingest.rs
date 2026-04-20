//! MT4 .htm ingest service (Plan 01-03 / INGEST-09 / INGEST-10).
//!
//! This is the load-bearing pipeline that wires Plan 01-01's parser to
//! Plan 01-02's repository through the typed Tauri command surface in
//! `commands::ingest`. The flow is straightforward but every step is
//! observable to the UI via `phalanx://ingest-progress` events:
//!
//! ```text
//!   read .htm bytes  ─▶  sha256 hash  ─▶  dedup pre-check (cheap)
//!                                          │
//!                                          ▼
//!                              parse_report (pure-domain)
//!                                          │
//!                       Single ◀───────────┴───────────▶ Optimization
//!                          │                                   │
//!                          ▼                                   ▼
//!                 backtest_runs::insert            optimization_runs::insert
//! ```
//!
//! Progress events fire at every stage transition so the Plan 01-04 Lab
//! UI can render a "Reading… Hashing… Parsing… Persisting…" indicator
//! for files larger than ~5 MB (broker reports balloon with embedded
//! GIFs even though `gif_strip` evicts them — the read itself takes
//! perceptible time).
//!
//! Dedup is enforced two ways: a cheap `find_by_source_hash` lookup
//! BEFORE we parse (so an already-imported file short-circuits without
//! the parser cost) AND the UNIQUE constraint on `source_hash` in both
//! tables (the actual race-safe enforcement). The pre-check is the user
//! affordance; the constraint is the contract.
//!
//! ## Testability
//!
//! The `run` function takes a `&AppHandle` for event emission, which is
//! awkward to construct in unit tests. The implementation factors the
//! orchestration into a `run_inner` helper that takes a `&mut dyn
//! FnMut(IngestProgress)` closure for emit; the public `run` wraps it
//! with a closure that calls `app.emit("phalanx://ingest-progress",
//! payload)`. Tests pass a `|_| {}` no-op (or a `Vec` collector when
//! they want to assert progress shape).

use std::path::Path;

use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use tauri::{AppHandle, Emitter};

use phalanx_mt4_parser::{ParsedReport, ParserError};

use crate::error::AppError;

// ─── Public payload types (cross IPC via specta::Type) ──────────────

/// Service-layer outcome — what the Tauri command returns to the UI.
///
/// `Stored` is the happy path; `AlreadyImported` is the dedup short-
/// circuit. Plan 01-04's Lab UI navigates to the run-detail view in
/// both cases (the existing row already has the data the user wanted).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum IngestOutcome {
    Stored { id: String, kind: StoredKind },
    AlreadyImported { id: String, kind: StoredKind },
}

/// Which table the row landed in. The UI may render different detail
/// affordances per kind (`Optimization` shows the parameter table,
/// `Single` shows trades + equity).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum StoredKind {
    Single,
    Optimization,
}

/// One progress event payload. Emitted on `phalanx://ingest-progress`
/// at every stage transition. The `tag = "stage"` shape makes the TS
/// discriminated union ergonomic for the Lab UI's progress component
/// (Plan 01-04). Phase 4+ may upgrade this to a typed tauri-specta
/// event channel; for Phase 1 the payload type ships through the
/// command-side bindings (see `commands/ingest.rs`).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(tag = "stage", rename_all = "snake_case")]
pub enum IngestProgress {
    Reading { file: String },
    Hashing { file: String, bytes: u64 },
    Parsing { file: String },
    Persisting { file: String },
    Done { file: String, id: String, kind: StoredKind },
    AlreadyImported { file: String, id: String, kind: StoredKind },
}

/// Tauri event name. Centralised so the frontend's listener URL stays
/// in lockstep with the emit site.
pub const INGEST_PROGRESS_EVENT: &str = "phalanx://ingest-progress";

// ─── Public entry point ─────────────────────────────────────────────

/// Ingest one MT4 Strategy Tester `.htm` report end-to-end. Returns the
/// new row's id (or the existing row's id if dedup'd).
///
/// The `app` handle is used only to emit `phalanx://ingest-progress`
/// events; pure data flow is encapsulated in `run_inner`.
pub async fn run(
    pool: &SqlitePool,
    app: &AppHandle,
    path: &Path,
) -> Result<IngestOutcome, AppError> {
    run_inner(pool, path, &mut |payload: IngestProgress| {
        if let Err(e) = app.emit(INGEST_PROGRESS_EVENT, &payload) {
            // Emission failure is non-fatal — the ingest still completes
            // and the command return value carries the outcome. We log
            // the failure so a regression in the event channel doesn't
            // disappear silently.
            tracing::warn!(error = %e, "failed to emit ingest progress event");
        }
    })
    .await
}

/// Internal orchestration with an injected emit closure — extracted so
/// integration tests in `tests/ingest.rs` can run the full pipeline
/// without a Tauri `AppHandle`. `pub` (rather than `pub(crate)`)
/// because cargo treats `tests/*.rs` as separate test crates that
/// only see the host crate's public API.
///
/// The closure's `Send` bound is load-bearing: the public `run`
/// wrapper is called from a `#[tauri::command]` async fn, and
/// `tauri::ipc::private::ResultFutureTag::future` requires the
/// returned future to be `Send`. A bare `&mut dyn FnMut(...)` drops
/// `Send`, and since the closure is held across an `.await`, the
/// future inherits the non-Send-ness. The bound below makes the
/// closure object explicitly `Send` so the captured-by-reference
/// future is also `Send`.
pub async fn run_inner(
    pool: &SqlitePool,
    path: &Path,
    emit: &mut (dyn FnMut(IngestProgress) + Send),
) -> Result<IngestOutcome, AppError> {
    let file_str = path.display().to_string();

    // ── Validate the path BEFORE we start emitting progress events.
    // A stat-only check is cheap and gives us a clean Err without
    // half-emitted progress.
    if !path.is_file() {
        return Err(AppError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("Not a file: {}", path.display()),
        )));
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());
    if !matches!(ext.as_deref(), Some("htm") | Some("html")) {
        return Err(AppError::Other(format!(
            "Not an .htm/.html file: {}",
            path.display()
        )));
    }

    // ── Stage 1: Reading.
    emit(IngestProgress::Reading {
        file: file_str.clone(),
    });
    let bytes = tokio::fs::read(path).await?;

    // ── Stage 2: Hashing (sha256 over raw bytes — same key the
    // parser fixtures + the placeholder importer used).
    emit(IngestProgress::Hashing {
        file: file_str.clone(),
        bytes: bytes.len() as u64,
    });
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let source_hash = format!("{:x}", hasher.finalize());

    // ── Dedup pre-check. We probe BOTH tables because we can't tell
    // which one has the prior row without parsing the report — and the
    // whole point of the pre-check is to skip parsing.
    if let Some(existing_id) =
        phalanx_repository::backtest_runs::find_by_source_hash(pool, &source_hash).await?
    {
        let kind = StoredKind::Single;
        emit(IngestProgress::AlreadyImported {
            file: file_str.clone(),
            id: existing_id.clone(),
            kind,
        });
        return Ok(IngestOutcome::AlreadyImported {
            id: existing_id,
            kind,
        });
    }
    if let Some(existing_id) =
        phalanx_repository::optimization_runs::find_by_source_hash(pool, &source_hash).await?
    {
        let kind = StoredKind::Optimization;
        emit(IngestProgress::AlreadyImported {
            file: file_str.clone(),
            id: existing_id.clone(),
            kind,
        });
        return Ok(IngestOutcome::AlreadyImported {
            id: existing_id,
            kind,
        });
    }

    // ── Stage 3: Parsing (pure-domain — no I/O).
    emit(IngestProgress::Parsing {
        file: file_str.clone(),
    });
    let parsed = phalanx_mt4_parser::parse_report(&bytes).map_err(|e: ParserError| {
        // ParserError::with_path is a no-op in Phase 1 but reserved as
        // the hook for Plan 01-x richer-context attachment.
        AppError::Parser(e.with_path(path))
    })?;

    // ── Stage 4: Persisting.
    emit(IngestProgress::Persisting {
        file: file_str.clone(),
    });
    let (id, kind) = match parsed {
        ParsedReport::Single(s) => {
            let id = phalanx_repository::backtest_runs::insert_single_run(
                pool,
                phalanx_repository::backtest_runs::SingleRunInput {
                    source_hash: &source_hash,
                    source_path: &file_str,
                    encoding: &s.encoding,
                    locale: s.locale,
                    build: s.build,
                    broker: &s.broker,
                    header: &s.header,
                    trades: &s.trades,
                    equity: &s.equity,
                },
            )
            .await?;
            (id, StoredKind::Single)
        }
        ParsedReport::Optimization(o) => {
            // OptimizationSummary doesn't carry symbol/period fields
            // (Phase 1 parser limitation — RESEARCH §6 documents the
            // optimization-detection scope). We synthesise sensible
            // defaults at the IPC boundary so the column-bound
            // OptimizationRunInput stays well-formed; Phase 2/4 may
            // extend the parser to extract these from the optimization
            // report header table.
            let parameter_sets_json = serde_json::to_string(&o.summary.parameter_sets)?;
            let now = chrono::Utc::now().naive_utc();
            let id = phalanx_repository::optimization_runs::insert_optimization_run(
                pool,
                phalanx_repository::optimization_runs::OptimizationRunInput {
                    source_hash: &source_hash,
                    source_path: &file_str,
                    encoding: &o.encoding,
                    locale: o.locale,
                    build: o.build,
                    broker: &o.broker,
                    symbol: "",
                    period_label: "(optimisation)",
                    period_start: now,
                    period_end: now,
                    parameter_set_count: o.summary.parameter_set_count,
                    parameter_sets_json: &parameter_sets_json,
                },
            )
            .await?;
            (id, StoredKind::Optimization)
        }
    };

    emit(IngestProgress::Done {
        file: file_str,
        id: id.clone(),
        kind,
    });
    Ok(IngestOutcome::Stored { id, kind })
}

