//! COMPL-01 — Disclaimer constant + text.
//!
//! The text ships from disk via `include_str!` so Compliance can update
//! `resources/disclaimer/v1.md` without touching code; bumping
//! [`DISCLAIMER_VERSION`] re-fires the modal on next launch.
//!
//! Plan 00-05 (onboarding) consumes this constant + text from the
//! frontend by exposing them through the `acknowledge_disclaimer` Tauri
//! command + `compliance_log` write. The persistence column lives in
//! `app_settings.disclaimer_version` (Plan 00-02 migration 0001).
//!
//! ## Bumping protocol (Compliance role)
//!
//! 1. Edit the copy in `phalanx/resources/disclaimer/v{N}.md` (or rename
//!    + create a new versioned file alongside the old one).
//! 2. Increment [`DISCLAIMER_VERSION`] from `N` to `N+1`.
//! 3. On next launch, every user whose stored `disclaimer_version < N+1`
//!    sees the modal again, re-acknowledges, and the new version is
//!    persisted via `repository::settings::set_disclaimer_acknowledged`.
//!
//! The discipline of a hand-bumped `i32` (NOT a build-time hash) forces
//! Compliance to consciously decide that a copy change is material
//! enough to re-prompt every user. Cosmetic edits (typos, punctuation)
//! should NOT bump the version.

/// Current disclaimer copy version. Bump when [`DISCLAIMER_TEXT`] changes
/// materially (legally meaningful wording shift, new prohibition, etc.).
///
/// Cross-checked at startup against `app_settings.disclaimer_version`
/// (singleton row from Plan 00-02 migration 0001).
pub const DISCLAIMER_VERSION: i32 = 1;

/// Disclaimer body shown in the first-run + version-bump modal.
///
/// Loaded at compile time from `phalanx/resources/disclaimer/v1.md`. The
/// markdown is rendered by the frontend (Plan 00-05).
///
/// The relative path resolves from this file:
///   `crates/phalanx-domain/src/disclaimer.rs`
///   -> `crates/phalanx-domain/src/`     (..)
///   -> `crates/phalanx-domain/`         (..)
///   -> `crates/`                         (..)
///   -> `src-tauri/`                      (..)
///   -> `phalanx/`                        (..)
///   -> `phalanx/resources/disclaimer/v1.md`
pub const DISCLAIMER_TEXT: &str =
    include_str!("../../../../resources/disclaimer/v1.md");

/// Returns `true` if the user must (re-)acknowledge the disclaimer.
///
/// Three cases:
/// * `None` — first run, never acknowledged → must acknowledge.
/// * `Some(v)` where `v < DISCLAIMER_VERSION` — copy bumped since last
///    ack → must re-acknowledge.
/// * `Some(v)` where `v >= DISCLAIMER_VERSION` — current (or future, in
///    the unlikely case of a downgrade) → skip the modal.
///
/// Plan 00-05's modal logic calls this on launch with the value loaded
/// from `app_settings.disclaimer_version`.
pub fn requires_re_acknowledgement(stored_version: Option<i32>) -> bool {
    match stored_version {
        None => true,
        Some(v) => v < DISCLAIMER_VERSION,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_run_requires_acknowledgement() {
        assert!(requires_re_acknowledgement(None));
    }

    #[test]
    fn older_version_requires_re_acknowledgement() {
        assert!(requires_re_acknowledgement(Some(0)));
    }

    #[test]
    fn current_version_does_not_require_re_acknowledgement() {
        assert!(!requires_re_acknowledgement(Some(DISCLAIMER_VERSION)));
    }

    #[test]
    fn future_version_does_not_require_re_acknowledgement() {
        // Defensive: if a downgrade somehow lands a higher stored
        // version, we don't re-prompt. Unlikely in practice.
        assert!(!requires_re_acknowledgement(Some(DISCLAIMER_VERSION + 1)));
    }

    #[test]
    fn disclaimer_text_contains_demo_only_clause() {
        // Pin the load-bearing phrase so a careless copy edit can't strip
        // the demo-only declaration without test feedback.
        assert!(
            DISCLAIMER_TEXT.contains("demo accounts only"),
            "disclaimer text must include the 'demo accounts only' clause; got: {DISCLAIMER_TEXT}"
        );
    }

    #[test]
    fn disclaimer_text_is_non_empty() {
        assert!(
            !DISCLAIMER_TEXT.trim().is_empty(),
            "disclaimer text must be non-empty"
        );
    }
}
