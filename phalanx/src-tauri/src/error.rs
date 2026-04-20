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

    #[error("{0}")]
    Other(String),
}

impl From<phalanx_methodology::MethodologyError> for AppError {
    fn from(e: phalanx_methodology::MethodologyError) -> Self {
        Self::Methodology(Box::new(e))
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
