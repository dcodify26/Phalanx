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
pub mod mt4;
pub mod onboarding;
pub mod ping;

pub use disclaimer::*;
pub use ingest::*;
pub use mt4::*;
pub use onboarding::*;
pub use ping::*;
