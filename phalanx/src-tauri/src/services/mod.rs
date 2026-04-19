//! Service-layer modules — the thin Rust glue between Tauri commands
//! and the pure-domain leaf crates. Plan 00-02 ships `storage_safety`
//! (the OneDrive/Dropbox/Google Drive refusal gate, FOUND-04). Later
//! plans will add `mt4_discovery`, `forward_test`, etc.

pub mod storage_safety;
