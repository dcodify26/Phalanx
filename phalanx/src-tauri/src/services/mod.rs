//! Service-layer modules — the thin Rust glue between Tauri commands
//! and the pure-domain leaf crates. Plan 00-02 ships `storage_safety`
//! (the OneDrive/Dropbox/Google Drive refusal gate, FOUND-04). Plan 05
//! adds `mt4_discovery` (assisted scan + strict validation + dynamic
//! FS-scope extension) and `sample_fixture` (one-click bundled .htm
//! import for the populated-Lab-on-first-run UX).

pub mod ingest;
pub mod mt4_discovery;
pub mod sample_fixture;
pub mod storage_safety;
