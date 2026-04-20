//! Error types for methodology loading + validation + migration.
//!
//! Each variant maps cleanly to a user-facing failure mode the host
//! surfaces at app startup (Phase 0) or at registry reload (Phase 2).
//! Display strings are designed to be actionable — for SchemaViolation
//! we include the JSON Pointer path of every offending instance so the
//! Phase 2 Methodology Editor can inline-mark errors.

use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum MethodologyError {
    /// The bundled JSON Schema itself failed to compile (this is a build-
    /// time bug in the schema author's work — should be impossible at
    /// runtime once shipped).
    #[error("Methodology JSON Schema failed to compile: {0}")]
    SchemaCompile(String),

    /// One or more validation rules were violated by the input YAML.
    /// The Vec contains pre-formatted "at <json-pointer>: <reason>"
    /// strings so the UI can render every error without re-walking
    /// the schema.
    #[error("Methodology schema validation failed: {}", .0.join("; "))]
    SchemaViolation(Vec<String>),

    /// YAML parser error (serde_norway). Wraps the upstream type so
    /// callers can still drill in if they want the line/column.
    #[error("Failed to parse methodology YAML: {0}")]
    Yaml(#[from] serde_norway::Error),

    /// JSON serde error (used for the post-validation deserialize step
    /// that converts the validated serde_json::Value into the typed
    /// Methodology struct).
    #[error("Failed to deserialize methodology JSON: {0}")]
    Json(#[from] serde_json::Error),

    /// A methodology references a `.tera` template file that doesn't
    /// exist in the templates directory the validator was given. This
    /// is the assert_template_exists check — proves the 1:1 binding
    /// at startup, not just at compile time.
    #[error("Methodology template '{template}' not found in {dir}")]
    TemplateMissing { template: String, dir: PathBuf },

    /// A methodology declares a `schema_version` value the migrator
    /// doesn't know how to bring forward to the current version.
    /// Phase 0 only knows about v=1; future versions will extend the
    /// match arm in `migrate_to_current`.
    #[error("Unknown methodology schema_version: {0}")]
    UnknownSchemaVersion(u64),

    /// File-system errors (used by `rewrite_file` for the atomic
    /// migration helper).
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// `save_methodology` called with a URL/route id that doesn't match
    /// the `id:` field in the YAML body. Plan 02-01 surfaces this so the
    /// editor can't accidentally overwrite a different methodology by
    /// renaming `id:` in the YAML body. The `url_id` is the path
    /// argument the caller passed (i.e. which file the registry expects
    /// to write); `file_id` is what the YAML body declared.
    #[error("Methodology id mismatch: route id '{url_id}' != yaml body id '{file_id}'")]
    IdMismatch { url_id: String, file_id: String },

    /// Two YAML files in the registry directory declared the same `id:`.
    /// `MethodologyRegistry::load_from_dir` rejects this loudly so a
    /// silent shadow of one methodology by another never ships.
    #[error("Duplicate methodology id '{0}' detected in registry directory")]
    DuplicateId(String),

    /// `MethodologyRegistry::get` was asked for an id that isn't in the
    /// registry. Plan 02-01's editor service surfaces this as a 404-ish
    /// "no such methodology" — separate from a load-time validation
    /// failure.
    #[error("No methodology with id '{0}'")]
    NotFound(String),
}
