//! Service-layer modules — the thin Rust glue between Tauri commands
//! and the pure-domain leaf crates. Plan 00-02 ships `storage_safety`
//! (the OneDrive/Dropbox/Google Drive refusal gate, FOUND-04). Plan 05
//! adds `mt4_discovery` (assisted scan + strict validation + dynamic
//! FS-scope extension) and `sample_fixture` (one-click bundled .htm
//! import for the populated-Lab-on-first-run UX).

pub mod ingest;
pub mod methodology;
pub mod mt4_discovery;
pub mod sample_fixture;
pub mod storage_safety;

// Plan 02-01 Task 3 pre-declared placeholders for Wave 2 plans. Each
// file is a single-line stub Plan 02-02 / Plan 02-03 OVERWRITES with
// the real service implementation. Pre-declared here so the downstream
// plans don't have to edit services/mod.rs and can run in parallel
// without conflicting on this file.
pub mod scoring;
pub mod tournament;

// ── Phase 03 ─────────────────────────────────────────────────────────────────
// Plan 03-01 Task 3 pre-declared placeholders for Wave 2 + Wave 3 plans.
// Plan 03-04 OVERWRITES services/generate.rs via full Write (not Edit).
pub mod generate;

// Plan 03-03 Task 3: hardened pre-scan of user's MT4/Experts/ folder.
// Regex-extracts magic number literals + reserves them as 'external'
// in magic_numbers table. Security-hardened: byte limit, wall-clock timeout,
// malformed-tolerant, symlink-safe.
pub mod magic_pre_scan;
