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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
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
