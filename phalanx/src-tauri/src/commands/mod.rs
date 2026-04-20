//! IPC command surface. Each command is `#[tauri::command] #[specta::specta]`
//! and exported through the tauri-specta `Builder` in `lib.rs`.
//!
//! NOTE: glob re-exports are required so that the helper symbols generated
//! by `#[tauri::command]` and `#[specta::specta]` (e.g. `__cmd__ping` and
//! `__specta__fn__ping`) are visible to the `collect_commands![]` macro
//! at the call site. Listing only the function name (e.g. `pub use ping::ping`)
//! drops the helpers and breaks compilation.

pub mod disclaimer;
pub mod ingest;
pub mod methodology;
pub mod mt4;
pub mod onboarding;
pub mod ping;

// Plan 02-01 Task 3 pre-declared placeholders for Wave 2 plans. Each
// file is a single-line stub Plan 02-02 / Plan 02-03 OVERWRITES with
// the real Tauri command surface. Pre-declared so the downstream plans
// don't have to edit commands/mod.rs and can run in parallel without
// conflicting on this file. NOTE: collect_commands![] in lib.rs is the
// shared file Wave 2 plans must register their commands through;
// see .planning/phases/02-methodology-tournament-scoring/02-02-PLAN.md
// for that coordination.
pub mod scoring;
pub mod tournament;

// ── Phase 03 ─────────────────────────────────────────────────────────────────
// Plan 03-01 Task 3 pre-declared placeholders for Wave 2 + Wave 3 plans.
// Plan 03-04 OVERWRITES commands/generate.rs via full Write (not Edit).
// NOTE: collect_commands![] in lib.rs is the shared file Plan 03-04 must
// register generate commands through; see the Phase 03 section comment in
// lib.rs for the coordination marker.
pub mod generate;

pub use disclaimer::*;
pub use ingest::*;
pub use methodology::*;
pub use mt4::*;
pub use onboarding::*;
pub use ping::*;
// Plan 02-01 placeholders — empty re-export until Plans 02-02/03 fill
// the modules with real Tauri commands. `unused_imports` suppressed
// because today these glob exports legitimately surface nothing.
#[allow(unused_imports)]
pub use scoring::*;
#[allow(unused_imports)]
pub use tournament::*;
// Plan 03-01 placeholder — empty re-export until Plan 03-04 fills the module.
#[allow(unused_imports)]
pub use generate::*;
