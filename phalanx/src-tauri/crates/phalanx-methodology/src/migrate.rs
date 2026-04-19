//! Forward-migration mechanism for the methodology schema.
//!
//! Phase 0 ships only the v=1 arm + the atomic-rewrite helper. The
//! shape is in place so Phase 2's first schema bump is a tiny diff:
//!   1. add `2 => migrate_v1_to_v2(raw)?` arm
//!   2. write the `migrate_v1_to_v2` function
//!   3. ship `_schema.v2.json`
//!   4. re-run `rewrite_file` against every YAML in the registry
//!      directory at startup.
//!
//! Per RESEARCH §3.3 — the v=1 arm is a no-op passthrough; the catch-all
//! returns `UnknownSchemaVersion` so a stray future-version YAML doesn't
//! silently fall through to validation against v1's schema.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::error::MethodologyError;

/// Bring a methodology YAML up to the current schema version. Phase 0
/// only knows about v=1 (passthrough); Phase 2+ adds match arms per bump.
///
/// Returns the (possibly-rewritten) YAML text. Even when the input is
/// already at the current version we round-trip through serde to
/// canonicalise key ordering — small price for migration determinism.
pub fn migrate_to_current(yaml_text: &str) -> Result<String, MethodologyError> {
    let raw: Value = serde_norway::from_str(yaml_text)?;
    let v = raw
        .get("schema_version")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let migrated = match v {
        1 => raw, // current; Phase 0 only arm
        // Phase 2+ extends:
        // 2 => migrate_v1_to_v2(raw)?,
        _ => return Err(MethodologyError::UnknownSchemaVersion(v)),
    };
    Ok(serde_norway::to_string(&migrated)?)
}

/// Atomically rewrite a methodology YAML file with its migrated form.
///
/// Pattern: write to `<path>.tmp`, fsync, rename. On Windows `rename`
/// is atomic only if both source and target live on the same volume,
/// which they do here (we always write the .tmp alongside the target).
///
/// Phase 2's first schema bump iterates every file in the registry
/// directory and calls this — never touches a file that's already at
/// the current version unless the migration result actually differs.
pub fn rewrite_file(path: &Path) -> Result<(), MethodologyError> {
    let original = fs::read_to_string(path)?;
    let migrated = migrate_to_current(&original)?;

    // No-op skip: avoid a needless write (and a needless mtime bump)
    // when migration was a passthrough that produced byte-identical
    // output.
    if migrated == original {
        return Ok(());
    }

    let tmp_path: PathBuf = {
        let mut p = path.as_os_str().to_owned();
        p.push(".tmp");
        PathBuf::from(p)
    };

    {
        let mut f = fs::File::create(&tmp_path)?;
        f.write_all(migrated.as_bytes())?;
        f.sync_all()?;
    }

    fs::rename(&tmp_path, path)?;
    Ok(())
}
