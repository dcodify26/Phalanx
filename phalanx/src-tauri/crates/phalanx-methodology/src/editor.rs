//! Editor-side helpers for the methodology registry.
//!
//! Plan 02-01 (Phase 2 wave 1) ships the atomic-write primitive the
//! service layer uses to persist edits. The full save flow (validate +
//! write + reload + per-id mutex) lives in
//! `phalanx-app::services::methodology` — that's where the AppState +
//! AppError types live, and where the per-id mutex is acquired.
//!
//! ## Atomic write contract
//!
//! `save_atomic(target, bytes)` writes `bytes` to `<target>.tmp`, calls
//! `sync_all`, then renames the temp file over `target`. On Windows
//! `rename` is atomic only if both source and target live on the same
//! volume — they do here because we always write the `.tmp` next to the
//! target. The pattern matches `migrate::rewrite_file` (Plan 00-03).
//!
//! Why this matters: a crash mid-write must NEVER leave a half-written
//! YAML on disk that fails schema validation at next startup. The temp
//! + rename pattern means the only two on-disk states are "old bytes"
//!   and "new bytes" — never "half of new".

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::error::MethodologyError;

/// Atomically write `bytes` to `target` via a temp file + sync + rename.
///
/// On any failure mid-flight (write error, fsync error, rename error)
/// the original `target` is left intact. The `.tmp` file may linger on
/// the disk in pathological cases (e.g. process killed between write
/// and rename) — the next successful save will overwrite it.
pub fn save_atomic(target: &Path, bytes: &[u8]) -> Result<(), MethodologyError> {
    // Build the tmp path by appending `.tmp` to the OsString form. We
    // can't use `with_extension` because that replaces `.yaml` instead
    // of appending — `methodology.v1.yaml.tmp` is what we want, not
    // `methodology.v1.tmp`.
    let tmp_path: PathBuf = {
        let mut p = target.as_os_str().to_owned();
        p.push(".tmp");
        PathBuf::from(p)
    };

    {
        let mut f = fs::File::create(&tmp_path)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        // f drops here, releasing the file handle before the rename.
    }

    fs::rename(&tmp_path, target)?;
    Ok(())
}
