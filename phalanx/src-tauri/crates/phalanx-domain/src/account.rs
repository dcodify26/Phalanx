//! COMPL-03 — Account types.
//!
//! The load-bearing safety invariant of v1: **the live-broker code path
//! does not exist**. [`AccountKind`] defines exactly one variant —
//! [`AccountKind::Demo`] — and every `match account.kind` site in the
//! codebase is exhaustive on `Demo` only.
//!
//! There is no runtime `is_live()` check, no feature flag, no config
//! switch. The variant simply isn't there. A `tests/compile_fail/
//! no_live_kind.rs` fixture (driven by `trybuild`) tries to construct
//! `AccountKind::Live` and asserts the fixture does NOT compile — if it
//! ever starts compiling, someone added the `Live` variant without the
//! COMPL-03 release sign-off and CI fails loudly.
//!
//! See `.planning/phases/00-foundation-compliance-gates/00-RESEARCH.md`
//! §5.2 for the full doctrine.

use serde::{Deserialize, Serialize};

/// What kind of trading account a forward-test, demo-broker enrolment,
/// or strategy run is attached to.
///
/// **v1 ships with `Demo` only.** The `Live` variant is deliberately
/// absent. Adding it requires:
///
/// 1. The COMPL-03 release sign-off (LIVE-01..04 requirements in
///    `REQUIREMENTS.md`).
/// 2. A Compliance + Legal review.
/// 3. UI affordances + re-verification gates per Phase 5 forward-test
///    policy.
///
/// The compile-fail test in `src-tauri/tests/compile_fail/no_live_kind.rs`
/// proves the variant is absent (it tries to construct
/// `AccountKind::Live` and asserts compilation fails). The
/// `scripts/audit-no-live-paths.ps1` audit greps for `AccountKind::Live`
/// and other live-broker patterns to prevent regressions sneaking in
/// outside this file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
    /// Demo trading account — the only account kind v1 supports.
    ///
    /// Plan 00-05's `confirm_demo_broker` command verifies demo-ness
    /// via the three-source check (`accounts.ini Server=` substring,
    /// `ACCOUNT_TRADE_MODE` via the file bridge, broker-name
    /// dictionary). Plan 05's `match account.kind` site is exhaustive
    /// on this variant.
    Demo,
    // COMPL-03 — `Live` variant deliberately absent in v1. See module
    // docs above + .planning/phases/00-foundation-compliance-gates/
    // 00-RESEARCH.md §5.2 for the full reasoning. The trybuild
    // compile-fail test asserts this absence; the audit script greps
    // for any reintroduction.
}

/// Typed payload for Plan 00-05's `confirm_demo_broker` Tauri command.
///
/// The `server` field is what the demo-verification gate checks against
/// the broker-name dictionary + the `accounts.ini Server=` substring.
/// `account_id` is the MT4 account number the user enrols. Plan 05
/// persists these into `app_settings.demo_broker_*` columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
pub struct DemoBroker {
    /// MT4 account number, as displayed by the terminal. Stored as
    /// String because some brokers prefix with letters or use leading
    /// zeros that must be preserved.
    pub account_id: String,
    /// MT4 server identifier, e.g. `IC-Demo`, `Pepperstone-Demo`.
    /// Matched against the broker dictionary at enrolment time.
    pub server: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_kind_demo_constructs() {
        let kind = AccountKind::Demo;
        assert_eq!(kind, AccountKind::Demo);
    }

    #[test]
    fn account_kind_serialises_snake_case() {
        let json = serde_json::to_string(&AccountKind::Demo).unwrap();
        assert_eq!(json, "\"demo\"");
    }

    #[test]
    fn account_kind_deserialises_snake_case() {
        let kind: AccountKind = serde_json::from_str("\"demo\"").unwrap();
        assert_eq!(kind, AccountKind::Demo);
    }

    #[test]
    fn account_kind_match_is_exhaustive_on_demo_only() {
        // If a future change adds a `Live` variant without the COMPL-03
        // sign-off, this match becomes non-exhaustive at compile time
        // (defense in depth on top of the trybuild compile-fail test).
        fn classify(kind: AccountKind) -> &'static str {
            match kind {
                AccountKind::Demo => "demo",
            }
        }
        assert_eq!(classify(AccountKind::Demo), "demo");
    }

    #[test]
    fn demo_broker_round_trips_through_json() {
        let original = DemoBroker {
            account_id: "00012345".to_string(),
            server: "IC-Demo".to_string(),
        };
        let json = serde_json::to_string(&original).unwrap();
        let round_tripped: DemoBroker = serde_json::from_str(&json).unwrap();
        assert_eq!(original, round_tripped);
    }
}
