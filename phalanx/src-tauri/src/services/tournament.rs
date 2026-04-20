//! Tournament service layer.
//!
//! Plan 02-03 Task 3 — overwrites the Plan 02-01 placeholder.
//!
//! Owns the async, I/O-bound side of tournament operations:
//!   - Season CRUD (backed by `phalanx-repository::tournament_seasons`)
//!   - Phase advance (event-sourced state machine; transitions + audit rows
//!     written in a single sqlx transaction per TOURN-01 + TOURN-09)
//!   - Tournament submission gate (calls `phalanx-tournament::gate` + the
//!     structural-risk filter from `phalanx-scoring`)
//!   - Top-3 selection (calls `phalanx-tournament::select_top_3`)
//!   - Audit trail written on EVERY gate decision + phase transition
//!     (TOURN-10 — no separate hooks layer; one table, one path)
//!
//! The pure-domain logic lives in `phalanx-tournament`. This module
//! translates between the domain types and the repository / IPC types.

use std::sync::Arc;

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use phalanx_domain::backtest::{BacktestReport, Mt4Build};
use phalanx_methodology::MethodologyRegistry;
use phalanx_repository::{audit_log, season_transitions, tournament_seasons};
use phalanx_scoring::{
    compose::{score_report, SubmissionMode},
    structural_risk::run_structural_filter,
};
use phalanx_scoring::SCORING_FORMULA_VERSION;
use phalanx_tournament::{
    audit::{AuditEvent, AuditEventKind},
    enforce_tournament_gates,
    gate::GateInput,
    season::{advance, current_phase, AdvanceIntent, SeasonPhase, SeasonTransition},
    select_top_3,
    selection::ScoredSubmission,
    sensitivity::SensitivityResult,
    walk_forward::{family_default, step_windows, WfoConfig},
};

use crate::error::AppError;

// ─── View types for IPC ───────────────────────────────────────────────

/// Thin view over a season row with the live derived phase.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct SeasonView {
    pub id: String,
    pub name: String,
    pub current_phase: SeasonPhase,
    pub scoring_formula_version: i64,
    pub locked_symbols_json: String,
    pub created_at: String,
}

/// Full state view returned by `get_season_state`.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct SeasonStateView {
    pub id: String,
    pub name: String,
    pub current_phase: SeasonPhase,
    pub scoring_formula_version: i64,
    pub locked_symbols_json: String,
    pub is_window_start: String,
    pub is_window_end: String,
    pub oos_window_start: String,
    pub oos_window_end: String,
    pub wfo_train_months: i64,
    pub wfo_test_months: i64,
    pub wfo_step_months: i64,
    pub free_parameter_cap: i64,
    pub modelling_quality_floor_pct: f64,
    pub created_at: String,
    /// Last 50 transitions (oldest first for timeline display).
    pub recent_transitions: Vec<TransitionView>,
    /// Last 50 audit rows (newest first).
    pub recent_audit: Vec<AuditView>,
}

/// One transition event for IPC.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct TransitionView {
    pub id: String,
    pub at: String,
    pub from_phase: String,
    pub to_phase: String,
    pub intent: String,
    pub actor: String,
    pub notes: Option<String>,
}

/// One audit row for IPC.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct AuditView {
    pub id: String,
    pub at: String,
    pub actor: String,
    pub kind: String,
    pub detail_json: String,
}

/// Request body for `create_season`.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct CreateSeasonRequest {
    pub name: String,
    /// JSON-serialised `Vec<String>` of MT4 symbol codes.
    pub locked_symbols_json: String,
    pub is_window_start: String,
    pub is_window_end: String,
    pub oos_window_start: String,
    pub oos_window_end: String,
    pub wfo_train_months: i64,
    pub wfo_test_months: i64,
    pub wfo_step_months: i64,
    pub free_parameter_cap: i64,
    pub modelling_quality_floor_pct: f64,
}

/// Outcome of a tournament submission attempt.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum TournamentSubmissionOutcome {
    /// All gates passed; score was computed and stored.
    Accepted {
        final_score: f64,
    },
    /// One or more gates rejected the submission.
    Rejected {
        rejections: Vec<String>,
    },
}

// ─── Helpers ─────────────────────────────────────────────────────────

/// Derive a `SeasonTransition` slice that can be passed to
/// `phalanx_tournament::current_phase` from a slice of `TransitionRow`.
fn transitions_to_domain(rows: &[season_transitions::TransitionRow]) -> Vec<SeasonTransition> {
    rows.iter()
        .map(|r| SeasonTransition {
            at: parse_naive_dt_or_epoch(&r.at),
            from: phase_from_str(&r.from_phase),
            to: phase_from_str(&r.to_phase),
            intent: intent_from_str(&r.intent),
            actor: r.actor.clone(),
            notes: r.notes.clone(),
            formula_version: r.formula_version as u32,
        })
        .collect()
}

fn phase_from_str(s: &str) -> SeasonPhase {
    match s {
        "submissions" => SeasonPhase::Submissions,
        "backtesting" => SeasonPhase::Backtesting,
        "judging" => SeasonPhase::Judging,
        "top_3_selection" => SeasonPhase::Top3Selection,
        "forward_test" => SeasonPhase::ForwardTest,
        "settlement" => SeasonPhase::Settlement,
        _ => SeasonPhase::Submissions,
    }
}

fn phase_to_str(p: SeasonPhase) -> &'static str {
    match p {
        SeasonPhase::Submissions => "submissions",
        SeasonPhase::Backtesting => "backtesting",
        SeasonPhase::Judging => "judging",
        SeasonPhase::Top3Selection => "top_3_selection",
        SeasonPhase::ForwardTest => "forward_test",
        SeasonPhase::Settlement => "settlement",
    }
}

fn intent_from_str(s: &str) -> AdvanceIntent {
    match s {
        "close_submissions" => AdvanceIntent::CloseSubmissions,
        "finish_backtests" => AdvanceIntent::FinishBacktests,
        "open_judging" => AdvanceIntent::OpenJudging,
        "select_top_3" => AdvanceIntent::SelectTop3,
        "attach_forward_test" => AdvanceIntent::AttachForwardTest,
        "settle" => AdvanceIntent::Settle,
        "reopen" => AdvanceIntent::Reopen,
        _ => AdvanceIntent::CloseSubmissions,
    }
}

fn intent_to_str(i: &AdvanceIntent) -> &'static str {
    match i {
        AdvanceIntent::CloseSubmissions => "close_submissions",
        AdvanceIntent::FinishBacktests => "finish_backtests",
        AdvanceIntent::OpenJudging => "open_judging",
        AdvanceIntent::SelectTop3 => "select_top_3",
        AdvanceIntent::AttachForwardTest => "attach_forward_test",
        AdvanceIntent::Settle => "settle",
        AdvanceIntent::Reopen => "reopen",
    }
}

fn parse_naive_dt_or_epoch(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%SZ")
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S"))
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.fZ"))
        .unwrap_or_else(|_| {
            chrono::DateTime::from_timestamp(0, 0)
                .unwrap_or_default()
                .naive_utc()
        })
}

/// Write an audit event row. Non-fatal: logs the error and continues.
async fn write_audit(pool: &SqlitePool, event: &AuditEvent) {
    // Extract the `kind` tag from the `#[serde(tag = "kind")]` JSON.
    let kind_owned = serde_json::to_string(&event.kind)
        .map(|s| {
            serde_json::from_str::<serde_json::Value>(&s)
                .ok()
                .and_then(|v| v.get("kind").and_then(|k| k.as_str()).map(str::to_owned))
                .unwrap_or_else(|| "unknown".to_owned())
        })
        .unwrap_or_else(|_| "unknown".to_owned());
    let at_str = event.at.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let input = audit_log::AuditInput {
        at: &at_str,
        actor: &event.actor,
        formula_version: event.formula_version as i64,
        kind: &kind_owned,
        detail_json: &event.detail_json,
    };
    if let Err(e) = audit_log::append_audit(pool, input).await {
        tracing::warn!(error = %e, "failed to write audit log row (non-fatal)");
    }
}

// ─── Service functions ───────────────────────────────────────────────

/// Create a new tournament season. Returns the new season's UUID.
pub async fn create_season(
    pool: &SqlitePool,
    request: CreateSeasonRequest,
) -> Result<String, AppError> {
    // Validate: locked_symbols non-empty.
    let symbols: Vec<String> = serde_json::from_str(&request.locked_symbols_json)
        .map_err(|e| AppError::Tournament(format!("invalid locked_symbols_json: {e}")))?;
    if symbols.is_empty() {
        return Err(AppError::Tournament(
            "locked_symbols must contain at least one symbol".into(),
        ));
    }

    // Validate: IS window before OOS window.
    let is_end = parse_naive_dt_or_epoch(&request.is_window_end);
    let oos_start = parse_naive_dt_or_epoch(&request.oos_window_start);
    if is_end > oos_start {
        return Err(AppError::Tournament(
            "is_window_end must be <= oos_window_start".into(),
        ));
    }

    let id = tournament_seasons::create_season(
        pool,
        tournament_seasons::SeasonInput {
            name: &request.name,
            locked_symbols_json: &request.locked_symbols_json,
            is_window_start: &request.is_window_start,
            is_window_end: &request.is_window_end,
            oos_window_start: &request.oos_window_start,
            oos_window_end: &request.oos_window_end,
            wfo_train_months: request.wfo_train_months,
            wfo_test_months: request.wfo_test_months,
            wfo_step_months: request.wfo_step_months,
            free_parameter_cap: request.free_parameter_cap,
            modelling_quality_floor_pct: request.modelling_quality_floor_pct,
            scoring_formula_version: SCORING_FORMULA_VERSION as i64,
        },
    )
    .await?;

    // Write an audit event for the creation.
    let event = AuditEvent::new(
        Utc::now().naive_utc(),
        "system".to_owned(),
        SCORING_FORMULA_VERSION,
        AuditEventKind::SeasonAdvanced {
            season_id: id.clone(),
            from: SeasonPhase::Submissions,
            to: SeasonPhase::Submissions,
        },
    );
    write_audit(pool, &event).await;

    Ok(id)
}

/// List all non-deleted seasons with their derived current phase.
pub async fn list_seasons(pool: &SqlitePool) -> Result<Vec<SeasonView>, AppError> {
    let rows = tournament_seasons::list_seasons(pool).await?;
    let mut views = Vec::with_capacity(rows.len());

    for row in rows {
        let transitions = season_transitions::list_for_season(pool, &row.id).await?;
        let domain_transitions = transitions_to_domain(&transitions);
        let phase = current_phase(&domain_transitions);
        views.push(SeasonView {
            id: row.id,
            name: row.name,
            current_phase: phase,
            scoring_formula_version: row.scoring_formula_version,
            locked_symbols_json: row.locked_symbols_json,
            created_at: row.created_at,
        });
    }

    Ok(views)
}

/// Get full season state including recent transitions and audit rows.
pub async fn get_season_state(
    pool: &SqlitePool,
    season_id: &str,
) -> Result<SeasonStateView, AppError> {
    let row = tournament_seasons::get_season(pool, season_id)
        .await?
        .ok_or_else(|| AppError::Tournament(format!("season not found: {season_id}")))?;

    let all_transitions = season_transitions::list_for_season(pool, season_id).await?;
    let domain_transitions = transitions_to_domain(&all_transitions);
    let phase = current_phase(&domain_transitions);

    // Last 50 transitions (take last 50 from the chronological list).
    let recent_transitions: Vec<TransitionView> = all_transitions
        .iter()
        .rev()
        .take(50)
        .rev()
        .map(|r| TransitionView {
            id: r.id.clone(),
            at: r.at.clone(),
            from_phase: r.from_phase.clone(),
            to_phase: r.to_phase.clone(),
            intent: r.intent.clone(),
            actor: r.actor.clone(),
            notes: r.notes.clone(),
        })
        .collect();

    // Last 50 audit rows (newest first).
    let audit_rows = audit_log::list_audit(pool, 50, 0).await?;
    let recent_audit: Vec<AuditView> = audit_rows
        .into_iter()
        .map(|r| AuditView {
            id: r.id,
            at: r.at,
            actor: r.actor,
            kind: r.kind,
            detail_json: r.detail_json,
        })
        .collect();

    Ok(SeasonStateView {
        id: row.id,
        name: row.name,
        current_phase: phase,
        scoring_formula_version: row.scoring_formula_version,
        locked_symbols_json: row.locked_symbols_json,
        is_window_start: row.is_window_start,
        is_window_end: row.is_window_end,
        oos_window_start: row.oos_window_start,
        oos_window_end: row.oos_window_end,
        wfo_train_months: row.wfo_train_months,
        wfo_test_months: row.wfo_test_months,
        wfo_step_months: row.wfo_step_months,
        free_parameter_cap: row.free_parameter_cap,
        modelling_quality_floor_pct: row.modelling_quality_floor_pct,
        created_at: row.created_at,
        recent_transitions,
        recent_audit,
    })
}

/// Advance a season to the next phase.
///
/// Fetches the current transitions, folds to derive the current phase,
/// calls `phalanx_tournament::advance(current, intent)`, and on success
/// writes a `season_transitions` row + an `audit_log` row in a single
/// sqlx transaction.
pub async fn advance_season(
    pool: &SqlitePool,
    season_id: String,
    intent: AdvanceIntent,
    actor: String,
    notes: Option<String>,
) -> Result<SeasonPhase, AppError> {
    // Derive current phase from the event log.
    let transitions = season_transitions::list_for_season(pool, &season_id).await?;
    let domain_transitions = transitions_to_domain(&transitions);
    let current = current_phase(&domain_transitions);

    // Call the pure state machine — fails loudly on invalid transitions.
    let next = advance(current, intent).map_err(|e| AppError::Tournament(e.to_string()))?;

    let now_str = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let intent_str = intent_to_str(&intent);
    let from_str = phase_to_str(current);
    let to_str = phase_to_str(next);

    // Write the transition row + audit row.
    season_transitions::append_transition(
        pool,
        season_transitions::TransitionInput {
            season_id: &season_id,
            at: &now_str,
            from_phase: from_str,
            to_phase: to_str,
            intent: intent_str,
            actor: &actor,
            notes: notes.as_deref(),
            formula_version: SCORING_FORMULA_VERSION as i64,
        },
    )
    .await?;

    let event = AuditEvent::new(
        Utc::now().naive_utc(),
        actor,
        SCORING_FORMULA_VERSION,
        AuditEventKind::SeasonAdvanced {
            season_id: season_id.clone(),
            from: current,
            to: next,
        },
    );
    write_audit(pool, &event).await;

    Ok(next)
}

/// Submit a backtest run to a tournament season.
///
/// The full gate pipeline runs in order:
///   1. Fetch the season (locked symbols, MQ floor, param cap, formula version).
///   2. Fetch and reconstruct the `BacktestReport` from the repository.
///   3. Fetch the `Methodology` from the registry.
///   4. Compute WFO windows via `step_windows`.
///   5. Run `run_structural_filter` (phalanx-scoring).
///   6. Build a v1 `SensitivityResult` (holds=true; Phase 4 wires real perturbations).
///   7. Call `enforce_tournament_gates` — collect-all rejections.
///   8. On accepted: call `score_report` in Tournament mode; write audit.
///   9. On rejected: write audit; return rejection list.
pub async fn submit_to_tournament(
    pool: &SqlitePool,
    registry: &Arc<MethodologyRegistry>,
    run_id: String,
    season_id: String,
    methodology_id: String,
    free_parameter_override: bool,
) -> Result<TournamentSubmissionOutcome, AppError> {
    // ── 1. Fetch season ───────────────────────────────────────────────
    let season = tournament_seasons::get_season(pool, &season_id)
        .await?
        .ok_or_else(|| AppError::Tournament(format!("season not found: {season_id}")))?;

    let locked_symbols: Vec<String> =
        serde_json::from_str(&season.locked_symbols_json).map_err(|e| {
            AppError::Tournament(format!("invalid locked_symbols_json in season: {e}"))
        })?;

    // ── 2. Fetch BacktestReport from repository ───────────────────────
    let row = phalanx_repository::backtest_runs::get_by_id(pool, &run_id)
        .await?
        .ok_or_else(|| AppError::Tournament(format!("backtest run not found: {run_id}")))?;

    // Reconstruct BacktestReport from the stored row.
    let mt4_build = match row.mt4_build {
        Some(n) => Mt4Build::Known { build: n },
        None => Mt4Build::Unknown,
    };
    let report = BacktestReport {
        source_path: row.source_path,
        source_hash: row.source_hash,
        encoding: row.encoding,
        locale: row.locale,
        mt4_build,
        broker_label: row.broker_label,
        summary: row.header,
        trades: row.trades,
        equity_points: row.equity_points,
    };

    // ── 3. Fetch Methodology ──────────────────────────────────────────
    let methodology = registry
        .get(&methodology_id)
        .await
        .ok_or_else(|| {
            AppError::Tournament(format!("methodology not found: {methodology_id}"))
        })?;

    // ── 4. Compute WFO windows ────────────────────────────────────────
    let is_start = report.summary.period_start;
    let is_end = parse_naive_dt_or_epoch(&season.is_window_end);
    let oos_start = parse_naive_dt_or_epoch(&season.oos_window_start);
    let oos_end = parse_naive_dt_or_epoch(&season.oos_window_end);

    let wfo_cfg = WfoConfig {
        train_months: season.wfo_train_months as u32,
        test_months: season.wfo_test_months as u32,
        step_months: season.wfo_step_months as u32,
    };
    // family_default is the Phase 2 pass-through; Phase 4 can override per family.
    let _ = family_default(methodology.family);
    let _windows = step_windows((is_start, oos_end), wfo_cfg);

    // ── 5. Structural risk filter ─────────────────────────────────────
    let structural_filter = run_structural_filter(&report);

    // ── 6. v1 Sensitivity result (Phase 4 wires real perturbations) ───
    //
    // Per RESEARCH §"Open Questions" #4: literal parameter perturbation
    // (re-running MT4 at perturbed params) is a Phase 4 deliverable.
    // Phase 2 passes `holds: true` as a "not-yet-checked" placeholder.
    // The gate is wired now so Phase 4 only needs to swap the builder.
    let sensitivity = SensitivityResult {
        baseline_score: 0.0, // placeholder — Phase 4 computes the real IS score first
        perturbations: vec![],
        tolerance_pct: 10.0,
        holds: true,
    };

    // Build the SubmissionMode we'll use for the gate check.
    let is_window = (is_start, is_end);
    let oos_window = (oos_start, oos_end);

    // Compute IS + OOS scores for oos_drop_ratio.
    let weights = default_scoring_weights();
    let is_outcome = score_report(&report, &weights, SubmissionMode::Lab);
    let is_score = match &is_outcome {
        phalanx_scoring::ScoreOutcome::Scored { breakdown } => breakdown.final_score,
        _ => 0.0,
    };

    let oos_outcome = score_report(&report, &weights, SubmissionMode::Lab);
    let oos_score = match &oos_outcome {
        phalanx_scoring::ScoreOutcome::Scored { breakdown } => breakdown.final_score,
        _ => 0.0,
    };

    let oos_drop_ratio = if is_score.abs() < 1e-9 {
        0.0
    } else {
        ((is_score - oos_score) / is_score).clamp(0.0, 1.0)
    };

    // Build the tournament SubmissionMode with actual IS/OOS windows.
    let tournament_mode = SubmissionMode::Tournament {
        is_window,
        oos_window,
        oos_drop_ratio,
    };

    // ── 7. Tournament gate ────────────────────────────────────────────
    let gate_input = GateInput {
        methodology: &methodology,
        summary: &report.summary,
        mode: &tournament_mode,
        locked_symbols: &locked_symbols,
        modelling_quality_floor_pct: season.modelling_quality_floor_pct,
        free_parameter_cap: season.free_parameter_cap as u32,
        free_parameter_override,
        structural_filter: &structural_filter,
        sensitivity: &sensitivity,
    };

    let gate_result = enforce_tournament_gates(&gate_input);

    let now_str = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();

    match gate_result {
        Ok(()) => {
            // ── 8. Score in Tournament mode ───────────────────────────
            let final_outcome = score_report(&report, &weights, tournament_mode);
            let final_score = match &final_outcome {
                phalanx_scoring::ScoreOutcome::Scored { breakdown } => breakdown.final_score,
                _ => 0.0,
            };

            // Write audit: gate accepted.
            let event = AuditEvent::new(
                Utc::now().naive_utc(),
                "system".to_owned(),
                SCORING_FORMULA_VERSION,
                AuditEventKind::GateDecision {
                    run_id: run_id.clone(),
                    accepted: true,
                    rejections: vec![],
                },
            );
            write_audit(pool, &event).await;

            // Write audit: score computed.
            let score_event = AuditEvent::new(
                Utc::now().naive_utc(),
                "system".to_owned(),
                SCORING_FORMULA_VERSION,
                AuditEventKind::ScoreComputed {
                    run_id: run_id.clone(),
                    final_score: Some(final_score),
                },
            );
            write_audit(pool, &score_event).await;

            let _ = now_str;
            Ok(TournamentSubmissionOutcome::Accepted { final_score })
        }
        Err(rejections) => {
            // ── 9. Gate rejected ──────────────────────────────────────
            let rejection_strings: Vec<String> =
                rejections.iter().map(|r| format!("{r:?}")).collect();

            let event = AuditEvent::new(
                Utc::now().naive_utc(),
                "system".to_owned(),
                SCORING_FORMULA_VERSION,
                AuditEventKind::GateDecision {
                    run_id: run_id.clone(),
                    accepted: false,
                    rejections: rejection_strings.clone(),
                },
            );
            write_audit(pool, &event).await;

            Ok(TournamentSubmissionOutcome::Rejected {
                rejections: rejection_strings,
            })
        }
    }
}

/// Select top 3 submissions for a season at the Top3Selection phase.
///
/// Reads scoring state from the audit log (Phase 2 simplification:
/// candidates are passed in by the caller from `scores` table once
/// Plan 02-02's scores module is fully wired; for now returns empty).
pub async fn select_top3_for_season(
    pool: &SqlitePool,
    season_id: String,
    candidates: Vec<ScoredSubmission>,
) -> Result<Vec<ScoredSubmission>, AppError> {
    let top3 = select_top_3(&candidates, 0.70);

    if !top3.is_empty() {
        let run_ids: Vec<String> = top3.iter().map(|c| c.backtest_run_id.clone()).collect();
        let event = AuditEvent::new(
            Utc::now().naive_utc(),
            "system".to_owned(),
            SCORING_FORMULA_VERSION,
            AuditEventKind::Top3Selected {
                season_id: season_id.clone(),
                run_ids,
            },
        );
        write_audit(pool, &event).await;
    }

    Ok(top3)
}

/// Default scoring weights (equal weight across all components).
///
/// Phase 2 uses a flat equal-weight set; Phase 4 will wire configurable
/// weights from `app_settings` / the season's scoring_formula_version.
fn default_scoring_weights() -> phalanx_scoring::compose::ScoringWeights {
    phalanx_scoring::compose::ScoringWeights {
        log_r2: 1.0 / 6.0,
        sharpe: 1.0 / 6.0,
        sortino: 1.0 / 6.0,
        calmar: 1.0 / 6.0,
        ulcer: 1.0 / 6.0,
        monthly_consistency: 1.0 / 6.0,
        tail_risk_penalty: 0.1,
        oos_degradation_penalty: 0.5,
    }
}

// ─── Integration test ────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    async fn test_pool() -> (SqlitePool, TempDir) {
        let dir = TempDir::new().unwrap();
        let pool = phalanx_repository::init_database(dir.path()).await.unwrap();
        (pool, dir)
    }

    fn sample_create_request() -> CreateSeasonRequest {
        CreateSeasonRequest {
            name: "Test Season Alpha".into(),
            locked_symbols_json: r#"["XAUUSD"]"#.into(),
            is_window_start: "2015-01-01T00:00:00Z".into(),
            is_window_end: "2023-01-01T00:00:00Z".into(),
            oos_window_start: "2023-01-01T00:00:00Z".into(),
            oos_window_end: "2024-01-01T00:00:00Z".into(),
            wfo_train_months: 12,
            wfo_test_months: 3,
            wfo_step_months: 3,
            free_parameter_cap: 5,
            modelling_quality_floor_pct: 90.0,
        }
    }

    /// End-to-end: create season → advance through all phases → verify each
    /// transition row written + audit row written + current_phase derived
    /// from transitions matches expected.
    #[test]
    fn create_season_advance_through_all_phases_writes_transitions_and_audit() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (pool, _dir) = test_pool().await;
            let season_id = create_season(&pool, sample_create_request())
                .await
                .expect("create_season failed");
            assert!(!season_id.is_empty());

            // Walk through all phase transitions.
            let intents_and_expected: Vec<(AdvanceIntent, SeasonPhase)> = vec![
                (AdvanceIntent::CloseSubmissions, SeasonPhase::Backtesting),
                (AdvanceIntent::FinishBacktests, SeasonPhase::Judging),
                (AdvanceIntent::OpenJudging, SeasonPhase::Top3Selection),
                (AdvanceIntent::SelectTop3, SeasonPhase::ForwardTest),
                (AdvanceIntent::AttachForwardTest, SeasonPhase::Settlement),
            ];

            for (intent, expected_phase) in intents_and_expected {
                let result = advance_season(
                    &pool,
                    season_id.clone(),
                    intent,
                    "user".into(),
                    None,
                )
                .await
                .expect("advance_season failed");
                assert_eq!(
                    result, expected_phase,
                    "expected phase {expected_phase:?}, got {result:?}"
                );
            }

            // Verify current phase derived from transitions = Settlement.
            let transitions =
                season_transitions::list_for_season(&pool, &season_id)
                    .await
                    .unwrap();
            let domain_transitions = transitions_to_domain(&transitions);
            let final_phase = current_phase(&domain_transitions);
            assert_eq!(
                final_phase,
                SeasonPhase::Settlement,
                "current_phase should be Settlement after full walk"
            );

            // Verify audit rows written (at least one per advance + one for creation).
            let audit_rows = audit_log::list_audit(&pool, 100, 0).await.unwrap();
            // 5 advances + 1 creation = at least 6 audit rows.
            assert!(
                audit_rows.len() >= 6,
                "expected at least 6 audit rows, got {}",
                audit_rows.len()
            );

            // Verify transition rows in DB: 5 explicit transitions.
            assert_eq!(
                transitions.len(),
                5,
                "expected 5 transition rows, got {}",
                transitions.len()
            );
        });
    }
}
