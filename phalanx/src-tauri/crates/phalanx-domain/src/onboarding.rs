//! Onboarding state machine — Rust-side authority (RESEARCH §4.1).
//!
//! The frontend reads this enum on launch via the `get_onboarding_state`
//! command and routes the user to the matching screen. Each step's
//! "complete" command (Plan 05) advances the state atomically and
//! persists it to `app_settings.onboarding_step` so the user can never
//! skip a step by closing devtools or restarting mid-flow.

use serde::{Deserialize, Serialize};

/// Where the user is in the strict first-run wizard.
///
/// Variants per RESEARCH §4.1. The discriminant is stored in
/// `app_settings.onboarding_step` as a snake_case string via the
/// `sqlx::Type` derive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type, specta::Type)]
#[sqlx(rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum OnboardingStep {
    /// "Not financial advice" disclaimer modal (COMPL-01). Cannot be
    /// closed; cannot be skipped; re-shown on every disclaimer-version
    /// bump and on every onboarding reset.
    Disclaimer,
    /// MT4 install discovery + path validation (ONBOARD-01).
    Mt4Paths,
    /// Demo broker designation; live accounts rejected at the gate
    /// (ONBOARD-03 + COMPL-03 belt-and-braces).
    DemoBroker,
    /// One-click bundled-fixture import so the user lands in a populated
    /// Lab view immediately (ONBOARD-05).
    SampleFixture,
    /// Onboarding finished — main app is reachable.
    Complete,
}

impl OnboardingStep {
    /// String form used in SQL (matches `#[sqlx(rename_all = "snake_case")]`).
    /// Useful when constructing UPDATE statements without going through
    /// the macro.
    pub fn as_sql_str(self) -> &'static str {
        match self {
            Self::Disclaimer => "disclaimer",
            Self::Mt4Paths => "mt4_paths",
            Self::DemoBroker => "demo_broker",
            Self::SampleFixture => "sample_fixture",
            Self::Complete => "complete",
        }
    }
}

/// Snapshot of the onboarding state surfaced to the frontend by
/// `get_onboarding_state`. Plan 05's `OnboardingRouter` reads this
/// once on mount + on every `OnboardingProgressed` event refetch and
/// renders the matching wizard step.
///
/// `step` is the server-authoritative source of truth — the frontend
/// MUST route off this field, never off the boolean flags. The flags
/// exist for UI affordances like "✓ Disclaimer acknowledged" badges in
/// Settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OnboardingState {
    pub step: OnboardingStep,
    pub disclaimer_acknowledged: bool,
    pub demo_broker_designated: bool,
    pub mt4_paths_confirmed: bool,
    pub sample_fixture_imported: bool,
    /// Phase 0 stub; Phase 5 wires the full Tickstory wizard. Always
    /// `false` after a fresh install.
    pub tickdata_configured: bool,
}

/// One candidate MT4 install discovered by `scan_mt4_installs`.
///
/// Not every field is required for a candidate to be displayable —
/// the frontend renders cards for every candidate and shows missing
/// fields ("terminal.exe not found") so the user can decide whether
/// to manually point at a different folder. Only `confirm_mt4_paths`
/// requires a fully-validated candidate (Plan 05 Test 8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Mt4InstallCandidate {
    /// Install root directory (parent of `terminal.exe` in installed
    /// mode; the per-broker hashed dir under `%APPDATA%/MetaQuotes/
    /// Terminal/<HASH>/` in portable mode).
    pub root: String,
    /// Path to `terminal.exe` if found, else `None`.
    pub terminal_exe: Option<String>,
    /// Path to the `Experts/` directory (writability tested at
    /// confirm-time, not scan-time).
    pub experts_dir: Option<String>,
    /// Path to `tester/files/` if found.
    pub tester_files_dir: Option<String>,
    /// Best-effort broker label parsed from `accounts.ini Server=` or
    /// `origin.txt`. Helps the user disambiguate multiple installs in
    /// the cards UI.
    pub broker_label: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sql_str_round_trip() {
        for step in [
            OnboardingStep::Disclaimer,
            OnboardingStep::Mt4Paths,
            OnboardingStep::DemoBroker,
            OnboardingStep::SampleFixture,
            OnboardingStep::Complete,
        ] {
            // Serde and as_sql_str must agree.
            let json = serde_json::to_string(&step).unwrap();
            let trimmed = json.trim_matches('"');
            assert_eq!(trimmed, step.as_sql_str());
        }
    }
}
