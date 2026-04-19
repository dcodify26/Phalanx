//! COMPL-03 — Compile-fail fixture (driven by `trybuild`).
//!
//! **This file MUST fail to compile.** If it ever compiles successfully,
//! someone added the `Live` variant to `phalanx_domain::AccountKind`
//! without the required COMPL-03 + LIVE-01..04 Compliance + Legal
//! sign-off. Roll the change back and trigger a Compliance review.
//!
//! The harness lives in `tests/trybuild.rs`. CI runs:
//!
//! ```bash
//! cargo test --manifest-path src-tauri/Cargo.toml --test trybuild
//! ```
//!
//! and asserts that compiling this file produces an error matching
//! "no variant or associated item named `Live` found for enum
//! `AccountKind`" (or similar).

use phalanx_domain::AccountKind;

fn main() {
    // This MUST fail to compile. The expected error is something like:
    //   error[E0599]: no variant or associated item named `Live` found
    //   for enum `AccountKind` in the current scope
    let _ = AccountKind::Live;
}
