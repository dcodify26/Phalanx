//! Error types for the phalanx-tournament crate.

use serde::{Deserialize, Serialize};

use crate::season::{AdvanceIntent, SeasonPhase};

/// Errors from the tournament state machine and gate logic.
#[derive(Debug, Clone, thiserror::Error, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TournamentError {
    /// A state machine transition was attempted that has no valid path
    /// from the current phase with the given intent.
    #[error("invalid transition from {from:?} with intent {intent:?}")]
    InvalidTransition {
        from: SeasonPhase,
        intent: AdvanceIntent,
    },

    /// A tournament gate rejected the submission. The inner `GateRejection`
    /// carries the specific reason(s).
    #[error("gate rejection: {0}")]
    GateRejection(String),

    /// An advance was attempted while the season is in a blocked state
    /// (e.g. waiting for top-3 to be manually confirmed).
    #[error("advance blocked: {0}")]
    AdvanceWhileBlocked(String),
}
