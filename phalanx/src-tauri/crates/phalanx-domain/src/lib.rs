//! Phalanx shared domain types.
//!
//! This is the leaf crate of the workspace — it depends on NO sibling
//! `phalanx-*` crates. Plans 02–04 populate it with concrete types as
//! they're needed (`OnboardingStep` lands in Plan 02; `Account`,
//! `BacktestRun`, `Methodology` follow in Plans 03–04).

#![forbid(unsafe_code)]

pub mod onboarding;

pub use onboarding::OnboardingStep;
