//! Application-wide error type. Plan 02 extends Plan 01's stub to cover
//! the storage-safety, configuration, and database failures that the
//! `setup` hook in `lib.rs` can encounter at startup.
//!
//! All variants serialise to a string so they can cross the IPC boundary
//! cleanly (`tauri::command` requires `Result<_, AppError>` to be Serde).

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
    Methodology(#[from] phalanx_methodology::MethodologyError),

    #[error("{0}")]
    Other(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
