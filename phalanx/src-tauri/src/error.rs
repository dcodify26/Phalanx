//! Application-wide error type. Plan 02 extends Plan 01's stub to cover
//! the storage-safety, configuration, and database failures that the
//! `setup` hook in `lib.rs` can encounter at startup.
//!
//! All variants serialise to a string so they can cross the IPC boundary
//! cleanly (`tauri::command` requires `Result<_, AppError>` to be Serde).
//!
//! NOTE on enum size: `Methodology(Box<MethodologyError>)` is intentionally
//! boxed. The methodology-error variant carries the largest payload (file
//! path + multi-line schema validation messages); boxing it keeps `AppError`
//! itself under clippy's `result_large_err` threshold so callers don't pay
//! for the worst-case variant on every `Result<_, AppError>` return.

use std::path::PathBuf;

use serde::{Serialize, Serializer};
use thiserror::Error;

/// The cloud-sync surfaces Phalanx refuses to install into.
///
/// SQLite WAL files corrupt under any of these (RESEARCH §7.1). Surfaced
/// in [`AppError::UnsafeStorageDir`] so the UI can render an actionable
/// message instead of an opaque "database error".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum SyncedFolderKind {
    OneDrive,
    Dropbox,
    GoogleDrive,
}

impl SyncedFolderKind {
    pub fn user_label(self) -> &'static str {
        match self {
            Self::OneDrive => "OneDrive",
            Self::Dropbox => "Dropbox",
            Self::GoogleDrive => "Google Drive",
        }
    }
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Storage directory '{path}' is inside {kind:?} — SQLite's WAL files corrupt under cloud sync. Choose a non-synced folder. Default: %LOCALAPPDATA%/Phalanx/")]
    UnsafeStorageDir {
        path: PathBuf,
        kind: SyncedFolderKind,
    },

    #[error("MT4 path invalid: {0}")]
    Mt4PathInvalid(String),

    #[error("Onboarding incomplete: {0}")]
    OnboardingIncomplete(String),

    #[error("Configuration load failed: {0}")]
    ConfigLoad(#[from] figment::Error),

    #[error("Database error: {0}")]
    Db(#[from] sqlx::Error),

    #[error("Database migration error: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Tauri error: {0}")]
    Tauri(#[from] tauri::Error),

    /// Methodology subsystem error — wraps the embedded-schema validator,
    /// the YAML parser, and the forward-migration mechanism. Any failure
    /// here at startup is fatal: it means the bundled schema and the
    /// bundled sample drifted apart, which would silently break Phase 2's
    /// registry. Surfaces from Plan 00-03's runtime resource-resolved
    /// smoke check (Pitfall G).
    #[error("Methodology subsystem error: {0}")]
    Methodology(Box<phalanx_methodology::MethodologyError>),

    /// MT4 .htm parser error — wraps phalanx-mt4-parser's stage-tagged
    /// errors. Surfaces from Plan 01-03's `services::ingest::run`. The
    /// inner `Display` impl includes which stage failed (encoding,
    /// locale, header, trade row, trade-count mismatch, decimal parse,
    /// optimization, suspicious, io) so the UI can render an actionable
    /// message verbatim.
    #[error("Parser error: {0}")]
    Parser(#[from] phalanx_mt4_parser::ParserError),

    /// Repository error from the backtest_runs / optimization_runs
    /// writers. Categorically separate from `Db` (which carries a raw
    /// `sqlx::Error`) and from `Migrate`. Stored as a `String` so the
    /// existing `Serialize`/`specta::Type` impl (which renders every
    /// `AppError` variant as the `Display` text) keeps working without
    /// the inner `RepositoryError` having to implement `Serialize` /
    /// `specta::Type`. The `From` impl below routes the structured
    /// variants back to their canonical `AppError` siblings (Sqlx →
    /// `Db`, Migrate → `Migrate`, Io → `Io`) so error-mapping callers
    /// stay exhaustive.
    #[error("Repository error: {0}")]
    Repository(String),

    /// Source already imported (dedup-by-source-hash short circuit).
    /// Plan 01-03's `services::ingest::run` returns this as the success
    /// path's `IngestOutcome::AlreadyImported` variant; if the dedup
    /// race lost (UNIQUE constraint hit on insert) the Repository error
    /// would translate here through the `From<RepositoryError>` impl.
    /// `existing_id` is the row id the user can navigate to.
    #[error("Source already imported (existing id: {existing_id})")]
    AlreadyImported { existing_id: String },

    /// Scoring subsystem error — pre-declared by Plan 02-01 Task 3 so
    /// Plan 02-02 (Wave 2) can use this variant without touching
    /// shared error.rs in parallel with Plan 02-03. Plan 02-02 wires
    /// the inner String to phalanx-scoring's structured error type.
    #[error("Scoring error: {0}")]
    Scoring(String),

    /// Tournament subsystem error — pre-declared by Plan 02-01 Task 3 so
    /// Plan 02-03 (Wave 2) can use this variant without touching
    /// shared error.rs in parallel with Plan 02-02. Plan 02-03 wires
    /// the inner String to phalanx-tournament's structured error type.
    #[error("Tournament error: {0}")]
    Tournament(String),

    // ── Phase 03 (Plan 03-04: generator) ─────────────────────────────────────
    // Pre-declared by Plan 03-01 Task 3 so Plans 03-02 / 03-03 / 03-04 can
    // use these variants without touching shared error.rs in parallel.
    // Plan 03-04 wires From<> impls for Generator + Lint.
    // Plan 03-03 wires From<RepositoryError::MagicNamespaceExhausted> → MagicExhausted.
    // DO NOT add From<> impls here — downstream plans own those.

    /// MQL4 generator subsystem error. Plan 03-04 fills the body.
    #[error("generator error: {0}")]
    Generator(String),

    /// Look-ahead lint failure. Plan 03-04 fills the body.
    #[error("lint error: {0}")]
    Lint(String),

    /// Magic number namespace exhausted (>= 1M claimed in the 8_000_000..8_999_999 range).
    /// Panic-replacement: surface gracefully via this variant instead of unwrap/panic.
    #[error("magic number namespace exhausted")]
    MagicExhausted,
    // ─────────────────────────────────────────────────────────────────────────

    #[error("{0}")]
    Other(String),
}

impl From<phalanx_methodology::MethodologyError> for AppError {
    fn from(e: phalanx_methodology::MethodologyError) -> Self {
        Self::Methodology(Box::new(e))
    }
}

/// Routes the structured `RepositoryError` variants back to the
/// canonical `AppError` siblings so callers don't have to write
/// match-arms over the repository's error shape. The two variants
/// without an `AppError` mirror (`InvalidStoragePath`, `Json`) collapse
/// into the `Repository` string variant — these are programming-bug
/// signals (e.g. data drift in a TEXT-stored Decimal column), not
/// user-facing failure modes.
impl From<phalanx_repository::RepositoryError> for AppError {
    fn from(e: phalanx_repository::RepositoryError) -> Self {
        match e {
            phalanx_repository::RepositoryError::Sqlx(s) => AppError::Db(s),
            phalanx_repository::RepositoryError::Migrate(m) => AppError::Migrate(m),
            phalanx_repository::RepositoryError::Io(io) => AppError::Io(io),
            phalanx_repository::RepositoryError::InvalidStoragePath(s) => {
                AppError::Repository(s)
            }
            phalanx_repository::RepositoryError::Json(e) => {
                AppError::Repository(format!("repository json error: {e}"))
            }
            // Plan 03-03: magic-number allocator errors.
            // Full host-layer mapping per plan 03-03 context: MagicNamespaceExhausted
            // routes to AppError::MagicExhausted (pre-declared in Plan 03-01).
            phalanx_repository::RepositoryError::MagicNamespaceExhausted => {
                AppError::MagicExhausted
            }
            phalanx_repository::RepositoryError::MagicAllocationConflict { attempts } => {
                AppError::Repository(format!(
                    "magic allocation conflict after {attempts} retries"
                ))
            }
            phalanx_repository::RepositoryError::MagicNotFound { magic } => {
                AppError::Repository(format!("magic number {magic} not found or revoked"))
            }
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

// Manual `specta::Type` impl so `AppError` can flow through tauri-specta
// commands (Plan 05). We surface as a plain `string` in TypeScript —
// the on-wire representation per `impl Serialize` above is exactly that.
// All structured handling lives Rust-side in `match` arms; the frontend
// gets a stringified message + uses substring matching for known reasons
// (e.g. "Onboarding incomplete: disclaimer" — fall back to disclaimer
// screen, asserted by the Plan 05 router test).
//
// Defer to `String::definition` so any future spec changes to how
// strings are represented stay in sync without touching this impl.
impl specta::Type for AppError {
    fn definition(types: &mut specta::Types) -> specta::datatype::DataType {
        <String as specta::Type>::definition(types)
    }
}
