//! Methodology registry — runtime container for the loaded YAML library.
//!
//! Plan 02-01 (Phase 2 wave 1) builds the registry on top of Plan 00-03's
//! frozen `MethodologyValidator`. The registry's responsibilities:
//!
//!   1. Load every `*.v1.yaml` file from a directory at startup, validate
//!      each against the embedded JSON Schema, and key the result map by
//!      `methodology.id` (METHOD-01 + METHOD-04).
//!   2. Reject duplicate ids loudly — the schema doesn't enforce
//!      uniqueness across files; the registry does.
//!   3. Expose read-side `list` + `get` methods for the editor + the
//!      Lab/Tournament UI (METHOD-04).
//!   4. Expose a write-side `reload` that re-runs the load pass + swaps
//!      the inner map atomically (METHOD-06 — wired through the editor).
//!   5. Hand out a per-id `tokio::sync::Mutex` so concurrent saves of the
//!      same methodology serialise (RESEARCH §Pitfall 7 — save race with
//!      registry reload).
//!
//! ## Concurrency contract
//!
//! - The inner `HashMap<String, Methodology>` lives behind a
//!   `tokio::sync::RwLock`. Read-side methods take the read lock; the
//!   reload-side method takes the write lock briefly to swap the map.
//! - The per-id save mutex map lives behind a `std::sync::Mutex` (cheap
//!   blocking — held only long enough to clone an `Arc<tokio::sync::Mutex>`
//!   out of the get-or-insert lookup).
//! - Callers MUST acquire `save_lock_for(id).lock().await` before calling
//!   `editor::save_atomic` + `reload` so per-id writes serialise. The
//!   global RwLock alone is not enough — two concurrent saves of the
//!   same id would race on the file write itself.
//!
//! ## Why `tokio::sync::RwLock` (not `std::sync::RwLock`)
//!
//! The host's Tokio runtime executes Tauri command handlers as `async`
//! futures. A `std::sync::RwLock::read()` call from inside an async
//! handler blocks the worker thread; under contention this can deadlock
//! because the executor can't switch to the writer task. `tokio::sync`
//! locks `.await` on contention without parking the worker. Per
//! RESEARCH §"Architecture Patterns" Pattern 1 + §Pitfall 7.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::{Mutex as AsyncMutex, RwLock};

use crate::error::MethodologyError;
use crate::model::Methodology;
use crate::validator::MethodologyValidator;

/// In-memory methodology library backed by YAML files in `dir`.
///
/// The struct holds the `dir` + the compiled `validator` for two reasons:
///   1. `reload()` re-walks `dir` after the editor saves — it doesn't
///      take a fresh path argument because the registry is single-source-
///      of-truth.
///   2. `validator()` is the same compiled `JSONSchema` used at startup —
///      the editor's `validate_methodology_text` reuses it to avoid
///      recompiling the schema per keystroke.
///
/// `inner` and `save_locks` are Arc-wrapped so the registry can be
/// cheaply Cloned into AppState (one Arc<MethodologyRegistry> shared
/// across every command handler).
/// Manual `Debug` impl below: `MethodologyValidator` wraps a
/// `jsonschema::JSONSchema` which doesn't derive `Debug`, so we can't
/// blanket-derive on the registry. We surface the dir + map size so
/// `expect_err` panics print something useful.
pub struct MethodologyRegistry {
    dir: PathBuf,
    validator: MethodologyValidator,
    inner: RwLock<HashMap<String, Methodology>>,
    /// Per-id save mutex map. The outer `std::sync::Mutex` is held only
    /// long enough to clone the inner `Arc<tokio::sync::Mutex>` out of
    /// the get-or-insert lookup; callers `.await` on the inner mutex.
    save_locks: std::sync::Mutex<HashMap<String, Arc<AsyncMutex<()>>>>,
}

impl std::fmt::Debug for MethodologyRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MethodologyRegistry")
            .field("dir", &self.dir)
            .finish_non_exhaustive()
    }
}

impl MethodologyRegistry {
    /// Construct a registry from `dir` — reads every `*.v1.yaml` file,
    /// validates against the embedded schema, and rejects duplicate ids.
    ///
    /// On any single-file failure (parse error, schema violation, or
    /// duplicate id) returns `Err` with the offending file's context —
    /// the host treats this as fatal at startup so the user can't reach
    /// the Lab with a half-broken registry.
    ///
    /// Files NOT matching `*.v1.yaml` (including the `_schema.v1.json`
    /// itself) are silently skipped. This keeps the schema file
    /// co-located with the methodology library without the registry
    /// having to special-case every non-methodology asset.
    pub async fn load_from_dir(dir: PathBuf) -> Result<Self, MethodologyError> {
        let validator = MethodologyValidator::from_embedded()?;
        let map = Self::scan_dir(&dir, &validator).await?;
        Ok(Self {
            dir,
            validator,
            inner: RwLock::new(map),
            save_locks: std::sync::Mutex::new(HashMap::new()),
        })
    }

    /// Pure-function-ish helper used by both `load_from_dir` and
    /// `reload`. Walks the directory, validates each `*.v1.yaml` file,
    /// rejects duplicate ids, and returns the loaded map.
    async fn scan_dir(
        dir: &Path,
        validator: &MethodologyValidator,
    ) -> Result<HashMap<String, Methodology>, MethodologyError> {
        let mut map: HashMap<String, Methodology> = HashMap::new();
        let read = std::fs::read_dir(dir)?;
        for entry in read {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            // Filename must end in `.v1.yaml`; the underscore-prefixed
            // `_schema.v1.json` (and any other co-located non-methodology
            // file) is ignored by this filter.
            if !name.ends_with(".v1.yaml") {
                continue;
            }
            let text = std::fs::read_to_string(&path)?;
            let methodology = validator.validate(&text)?;
            if let Some(prev) = map.insert(methodology.id.clone(), methodology.clone()) {
                // Inserting returned the prior value → duplicate id.
                tracing::error!(
                    duplicate_id = %prev.id,
                    "two methodology files declared the same id"
                );
                return Err(MethodologyError::DuplicateId(prev.id));
            }
        }
        Ok(map)
    }

    /// Snapshot every methodology in stable id-sorted order. Cheap clone
    /// — the Methodology struct is small (no embedded data files).
    pub async fn list(&self) -> Vec<Methodology> {
        let guard = self.inner.read().await;
        let mut out: Vec<Methodology> = guard.values().cloned().collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    /// Lookup one methodology by id. Returns `None` for unknown ids —
    /// callers translate to `MethodologyError::NotFound` if they want
    /// the Result-shaped variant (the editor service does this).
    pub async fn get(&self, id: &str) -> Option<Methodology> {
        let guard = self.inner.read().await;
        guard.get(id).cloned()
    }

    /// Re-walk `dir`, re-validate every YAML, and atomically swap the
    /// inner map. Called by the editor after a successful save so the
    /// registry's view of the just-saved methodology refreshes without
    /// app restart (METHOD-04).
    ///
    /// On failure (any file fails validation OR a duplicate id appears)
    /// the inner map is LEFT UNCHANGED — partial reloads are forbidden.
    pub async fn reload(&self) -> Result<(), MethodologyError> {
        let map = Self::scan_dir(&self.dir, &self.validator).await?;
        let mut guard = self.inner.write().await;
        *guard = map;
        Ok(())
    }

    /// Compute the on-disk path for a methodology id. Used by the editor
    /// to know where to write `<id>.v1.yaml`. Does NOT verify the file
    /// exists — that's the validator's job.
    pub fn path_for(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.v1.yaml"))
    }

    /// The compiled JSON Schema validator. Editor + reload share this
    /// instance — recompiling the schema per keystroke would be silly.
    pub fn validator(&self) -> &MethodologyValidator {
        &self.validator
    }

    /// Per-id save mutex — get-or-insert pattern. Two concurrent saves
    /// of the same id contend on this mutex; saves of different ids
    /// proceed in parallel.
    ///
    /// The returned `Arc` is the canonical mutex for that id — the
    /// caller `.await`s on `.lock()`. The outer `std::sync::Mutex` is
    /// held only long enough to clone the Arc out of the map (no `.await`
    /// happens while it's held — safe to use a blocking mutex here).
    pub fn save_lock_for(&self, id: &str) -> Arc<AsyncMutex<()>> {
        let mut locks = self
            .save_locks
            .lock()
            .expect("save_locks mutex poisoned");
        Arc::clone(
            locks
                .entry(id.to_string())
                .or_insert_with(|| Arc::new(AsyncMutex::new(()))),
        )
    }

    /// The directory the registry watches. Exposed for diagnostics +
    /// the smoke check.
    pub fn dir(&self) -> &Path {
        &self.dir
    }
}
