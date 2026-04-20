//! Phalanx shared domain types.
//!
//! This is the leaf crate of the workspace — it depends on NO sibling
//! `phalanx-*` crates. Plans 02–04 populate it with concrete types as
//! they're needed (`OnboardingStep` lands in Plan 02; the disclaimer
//! surface + `AccountKind` + `DemoBroker` land in Plan 04; the rest
//! follow in later phases).

#![forbid(unsafe_code)]

pub mod account;
pub mod backtest;
pub mod disclaimer;
pub mod onboarding;

pub use account::{AccountKind, DemoBroker};
pub use disclaimer::{requires_re_acknowledgement, DISCLAIMER_TEXT, DISCLAIMER_VERSION};
pub use onboarding::{Mt4InstallCandidate, OnboardingState, OnboardingStep};

// Phase 1 backtest-domain types — shared between phalanx-mt4-parser
// (producer), phalanx-repository (persistence), and the Tauri host's
// IPC layer (Plan 01-03).
pub use backtest::{
    BacktestReport, BrokerLabel, EquityPoint, EquityPointKind, Locale, Mt4Build, Operation,
    SummaryMetrics, Trade, TradeKind,
};
