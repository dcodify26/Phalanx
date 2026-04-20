//! Tests for the tournament gate (phalanx_tournament::gate).
//! Tests 6–14 per the 02-03-PLAN.md behavior spec.

mod common;

use phalanx_scoring::compose::SubmissionMode;
use phalanx_scoring::structural_risk::{RiskFilterCheck, RiskFilterReport};
use phalanx_tournament::gate::{enforce_tournament_gates, GateInput, GateRejection};

fn passing_symbols() -> Vec<String> {
    vec!["XAUUSD".into(), "EURUSD".into()]
}

/// Build a passing RiskFilterReport (no violations).
fn passing_filter() -> RiskFilterReport {
    RiskFilterReport {
        passed: true,
        checks: vec![],
    }
}

/// Build a failing RiskFilterReport with a martingale violation.
fn failing_filter(name: &str, message: &str) -> RiskFilterReport {
    RiskFilterReport {
        passed: false,
        checks: vec![RiskFilterCheck {
            name: name.to_string(),
            passed: false,
            details: message.to_string(),
        }],
    }
}

/// Test 6 — Lab mode rejected when forced through tournament gate.
#[test]
fn tournament_gate_rejects_missing_oos_metadata() {
    let summary = common::passing_summary();
    let methodology = common::methodology_with_n_params(2);
    let mode = SubmissionMode::Lab;
    let locked = passing_symbols();
    let filter = passing_filter();
    let sens = common::passing_sensitivity();
    let input = GateInput {
        methodology: &methodology,
        summary: &summary,
        mode: &mode,
        locked_symbols: &locked,
        modelling_quality_floor_pct: 90.0,
        free_parameter_cap: 5,
        free_parameter_override: false,
        structural_filter: &filter,
        sensitivity: &sens,
    };
    let result = enforce_tournament_gates(&input);
    assert!(result.is_err(), "expected rejection for Lab mode");
    let rejections = result.unwrap_err();
    assert!(
        rejections.iter().any(|r| matches!(r, GateRejection::ModeNotTournament)),
        "expected ModeNotTournament, got {rejections:?}"
    );
}

/// Test 7 — modelling quality below floor rejected.
#[test]
fn tournament_gate_rejects_modelling_quality_below_floor() {
    let mut summary = common::passing_summary();
    summary.modelling_quality_pct = 85.0;
    let methodology = common::methodology_with_n_params(2);
    let mode = common::tournament_mode(&summary);
    let locked = vec!["XAUUSD".into()];
    let filter = passing_filter();
    let sens = common::passing_sensitivity();
    let input = GateInput {
        methodology: &methodology,
        summary: &summary,
        mode: &mode,
        locked_symbols: &locked,
        modelling_quality_floor_pct: 90.0,
        free_parameter_cap: 5,
        free_parameter_override: false,
        structural_filter: &filter,
        sensitivity: &sens,
    };
    let result = enforce_tournament_gates(&input);
    assert!(result.is_err());
    let rejections = result.unwrap_err();
    assert!(
        rejections.iter().any(|r| matches!(
            r,
            GateRejection::ModellingQualityBelowFloor { actual, floor }
            if *actual == 85.0 && *floor == 90.0
        )),
        "expected ModellingQualityBelowFloor(85, 90), got {rejections:?}"
    );
}

/// Test 8 — zero spread rejected.
#[test]
fn tournament_gate_rejects_zero_spread() {
    let mut summary = common::passing_summary();
    summary.spread_label = "0".into();
    let methodology = common::methodology_with_n_params(2);
    let mode = common::tournament_mode(&summary);
    let locked = vec!["XAUUSD".into()];
    let filter = passing_filter();
    let sens = common::passing_sensitivity();
    let input = GateInput {
        methodology: &methodology,
        summary: &summary,
        mode: &mode,
        locked_symbols: &locked,
        modelling_quality_floor_pct: 90.0,
        free_parameter_cap: 5,
        free_parameter_override: false,
        structural_filter: &filter,
        sensitivity: &sens,
    };
    let result = enforce_tournament_gates(&input);
    assert!(result.is_err());
    let rejections = result.unwrap_err();
    assert!(
        rejections.iter().any(|r| matches!(r, GateRejection::ZeroSpread)),
        "expected ZeroSpread, got {rejections:?}"
    );
}

/// Test 9 — below 200 trades rejected.
#[test]
fn tournament_gate_rejects_below_200_trades() {
    let mut summary = common::passing_summary();
    summary.total_trades = 199;
    let methodology = common::methodology_with_n_params(2);
    let mode = common::tournament_mode(&summary);
    let locked = vec!["XAUUSD".into()];
    let filter = passing_filter();
    let sens = common::passing_sensitivity();
    let input = GateInput {
        methodology: &methodology,
        summary: &summary,
        mode: &mode,
        locked_symbols: &locked,
        modelling_quality_floor_pct: 90.0,
        free_parameter_cap: 5,
        free_parameter_override: false,
        structural_filter: &filter,
        sensitivity: &sens,
    };
    let result = enforce_tournament_gates(&input);
    assert!(result.is_err());
    let rejections = result.unwrap_err();
    assert!(
        rejections.iter().any(|r| matches!(
            r,
            GateRejection::TooFewTrades { count, threshold }
            if *count == 199 && *threshold == 200
        )),
        "expected TooFewTrades(199, 200), got {rejections:?}"
    );
}

/// Test 10 — structural filter fail rejected.
#[test]
fn tournament_gate_rejects_structural_filter_fail() {
    let summary = common::passing_summary();
    let methodology = common::methodology_with_n_params(2);
    let mode = common::tournament_mode(&summary);
    let locked = vec!["XAUUSD".into()];
    let filter = failing_filter("martingale", "Martingale position sizing detected");
    let sens = common::passing_sensitivity();
    let input = GateInput {
        methodology: &methodology,
        summary: &summary,
        mode: &mode,
        locked_symbols: &locked,
        modelling_quality_floor_pct: 90.0,
        free_parameter_cap: 5,
        free_parameter_override: false,
        structural_filter: &filter,
        sensitivity: &sens,
    };
    let result = enforce_tournament_gates(&input);
    assert!(result.is_err());
    let rejections = result.unwrap_err();
    assert!(
        rejections.iter().any(|r| matches!(r, GateRejection::StructuralFilterFailed { reasons } if !reasons.is_empty())),
        "expected StructuralFilterFailed, got {rejections:?}"
    );
}

/// Test 11 — too many free parameters without override rejected.
#[test]
fn tournament_gate_rejects_too_many_free_parameters_without_override() {
    let summary = common::passing_summary();
    let methodology = common::methodology_with_n_params(6);
    let mode = common::tournament_mode(&summary);
    let locked = vec!["XAUUSD".into()];
    let filter = passing_filter();
    let sens = common::passing_sensitivity();
    let input = GateInput {
        methodology: &methodology,
        summary: &summary,
        mode: &mode,
        locked_symbols: &locked,
        modelling_quality_floor_pct: 90.0,
        free_parameter_cap: 5,
        free_parameter_override: false,
        structural_filter: &filter,
        sensitivity: &sens,
    };
    let result = enforce_tournament_gates(&input);
    assert!(result.is_err());
    let rejections = result.unwrap_err();
    assert!(
        rejections.iter().any(|r| matches!(
            r,
            GateRejection::TooManyFreeParameters { count, max }
            if *count == 6 && *max == 5
        )),
        "expected TooManyFreeParameters(6, 5), got {rejections:?}"
    );
}

/// Test 12 — too many free parameters WITH override passes that gate.
#[test]
fn tournament_gate_passes_too_many_free_parameters_with_override() {
    let summary = common::passing_summary();
    let methodology = common::methodology_with_n_params(6);
    let mode = common::tournament_mode(&summary);
    let locked = vec!["XAUUSD".into()];
    let filter = passing_filter();
    let sens = common::passing_sensitivity();
    let input = GateInput {
        methodology: &methodology,
        summary: &summary,
        mode: &mode,
        locked_symbols: &locked,
        modelling_quality_floor_pct: 90.0,
        free_parameter_cap: 5,
        free_parameter_override: true, // override enabled
        structural_filter: &filter,
        sensitivity: &sens,
    };
    let result = enforce_tournament_gates(&input);
    assert!(
        result.is_ok(),
        "expected Ok with override=true, got {result:?}"
    );
}

/// Test 13 — symbol not in locked set rejected.
#[test]
fn tournament_gate_rejects_symbol_not_in_locked_set() {
    let mut summary = common::passing_summary();
    summary.symbol = "EURUSD".into();
    let methodology = common::methodology_with_n_params(2);
    let mode = common::tournament_mode(&summary);
    let locked = vec!["XAUUSD".into(), "GBPJPY".into()]; // EURUSD not here
    let filter = passing_filter();
    let sens = common::passing_sensitivity();
    let input = GateInput {
        methodology: &methodology,
        summary: &summary,
        mode: &mode,
        locked_symbols: &locked,
        modelling_quality_floor_pct: 90.0,
        free_parameter_cap: 5,
        free_parameter_override: false,
        structural_filter: &filter,
        sensitivity: &sens,
    };
    let result = enforce_tournament_gates(&input);
    assert!(result.is_err());
    let rejections = result.unwrap_err();
    assert!(
        rejections.iter().any(|r| matches!(
            r,
            GateRejection::SymbolNotLocked { symbol, .. }
            if symbol == "EURUSD"
        )),
        "expected SymbolNotLocked(EURUSD), got {rejections:?}"
    );
}

/// Test 14 — happy path: all gates pass.
#[test]
fn tournament_gate_passes_when_all_gates_pass() {
    let summary = common::passing_summary();
    let methodology = common::methodology_with_n_params(3);
    let mode = common::tournament_mode(&summary);
    let locked = vec!["XAUUSD".into()];
    let filter = passing_filter();
    let sens = common::passing_sensitivity();
    let input = GateInput {
        methodology: &methodology,
        summary: &summary,
        mode: &mode,
        locked_symbols: &locked,
        modelling_quality_floor_pct: 90.0,
        free_parameter_cap: 5,
        free_parameter_override: false,
        structural_filter: &filter,
        sensitivity: &sens,
    };
    let result = enforce_tournament_gates(&input);
    assert!(result.is_ok(), "expected Ok, got {result:?}");
}
