//! Audit event types — every gate decision, state transition, and top-3
//! selection writes an `AuditEvent` to the `audit_log` table (TOURN-10).
//!
//! These structs are consumed by `services/tournament.rs` which serialises
//! them to JSON and writes rows via `phalanx_repository::audit_log::append_audit`.
//!
//! The audit log is the single mechanism for TOURN-01 (state persistence),
//! TOURN-09 (gate decision recording), and TOURN-10 (comprehensive audit
//! trail) — they collapse into one append-only log.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::season::SeasonPhase;

/// One entry in the tournament audit log.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct AuditEvent {
    /// When this event occurred (UTC).
    pub at: NaiveDateTime,
    /// Who triggered the event ("user" | "system").
    pub actor: String,
    /// Scoring formula version active at the time.
    pub formula_version: u32,
    /// The specific event kind + payload.
    pub kind: AuditEventKind,
    /// JSON-serialised detail payload for the UI and future queries.
    /// Populated by `serde_json::to_string(&kind)`.
    pub detail_json: String,
}

/// All events that can appear in the audit log.
///
/// Tagged with `#[serde(tag = "kind", rename_all = "snake_case")]` so the
/// `kind` column in the DB (the tag) matches the `detail_json` column
/// (the content) — the schema intentionally does NOT add a CHECK constraint
/// on the `kind` column so new variants can be added in Phase 5+ without
/// a migration.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuditEventKind {
    /// A composite score was computed (or failed) for a backtest run.
    ScoreComputed {
        run_id: String,
        final_score: Option<f64>,
    },
    /// A tournament gate decision was recorded.
    GateDecision {
        run_id: String,
        accepted: bool,
        rejections: Vec<String>,
    },
    /// A season advanced to a new phase.
    SeasonAdvanced {
        season_id: String,
        from: SeasonPhase,
        to: SeasonPhase,
    },
    /// Top 3 submissions selected for forward-testing.
    Top3Selected {
        season_id: String,
        run_ids: Vec<String>,
    },
    /// The methodology registry was reloaded.
    RegistryReloaded {
        count: u32,
    },
}

impl AuditEvent {
    /// Construct an `AuditEvent` with the `detail_json` auto-populated
    /// from the `kind` field. Panics only if `serde_json` fails to
    /// serialise a known-good enum value (should never happen).
    pub fn new(
        at: NaiveDateTime,
        actor: impl Into<String>,
        formula_version: u32,
        kind: AuditEventKind,
    ) -> Self {
        let detail_json =
            serde_json::to_string(&kind).expect("AuditEventKind is always serialisable");
        Self {
            at,
            actor: actor.into(),
            formula_version,
            kind,
            detail_json,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ts(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap()
    }

    #[test]
    fn audit_event_new_populates_detail_json() {
        let event = AuditEvent::new(
            ts("2024-01-01T00:00:00"),
            "user",
            1,
            AuditEventKind::GateDecision {
                run_id: "abc".into(),
                accepted: true,
                rejections: vec![],
            },
        );
        assert!(!event.detail_json.is_empty());
        assert!(event.detail_json.contains("gate_decision"));
    }

    #[test]
    fn audit_event_kind_round_trips() {
        let kind = AuditEventKind::SeasonAdvanced {
            season_id: "s1".into(),
            from: SeasonPhase::Judging,
            to: SeasonPhase::Top3Selection,
        };
        let json = serde_json::to_string(&kind).unwrap();
        let parsed: AuditEventKind = serde_json::from_str(&json).unwrap();
        assert!(
            matches!(parsed, AuditEventKind::SeasonAdvanced { season_id, from, to }
                if season_id == "s1"
                && from == SeasonPhase::Judging
                && to == SeasonPhase::Top3Selection
            )
        );
    }
}
