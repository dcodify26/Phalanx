//! Tournament season state machine + WFO stepper + gate + selection + audit.
//!
//! Pure-domain crate (no I/O, no async, no tokio, no sqlx, no tauri).
//! All business logic lives here; the host's `services/tournament.rs`
//! calls into this crate and then persists via `phalanx-repository`.
//!
//! ## Design
//!
//! Event-sourced: current season phase = fold of `season_transitions`
//! events (TOURN-01 + TOURN-09 + TOURN-10 collapse into one mechanism).
//! Audit log is the gate-decision append log; every state transition AND
//! every gate decision writes a row so the full audit trail is always
//! available without a separate "hooks" layer.
//!
//! ## Pure-crate invariant
//!
//! `cargo tree -p phalanx-tournament` MUST NOT show tokio, sqlx, or tauri.
//! Only `phalanx-domain`, `phalanx-methodology`, `phalanx-scoring`,
//! `serde`, `serde_json`, `chrono`, `thiserror`, and `specta` are allowed.

#![forbid(unsafe_code)]

pub mod audit;
pub mod error;
pub mod gate;
pub mod season;
pub mod selection;
pub mod sensitivity;
pub mod walk_forward;

// Convenience re-exports for the host layer.
pub use audit::{AuditEvent, AuditEventKind};
pub use error::TournamentError;
pub use gate::{enforce_tournament_gates, GateInput, GateRejection};
pub use season::{advance, current_phase, AdvanceIntent, SeasonPhase, SeasonTransition};
pub use selection::{select_top_3, ScoredSubmission};
pub use sensitivity::{evaluate, PerturbationOutcome, SensitivityResult};
pub use walk_forward::{family_default, step_windows, WfoConfig, WfoWindow};
