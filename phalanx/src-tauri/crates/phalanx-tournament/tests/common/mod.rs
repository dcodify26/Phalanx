//! Shared test fixtures for phalanx-tournament integration tests.
//!
//! Each fixture function is `pub` so it can be used by all integration test
//! files under `tests/`. Clippy flags unused functions when only a subset of
//! tests run, so we allow dead_code here.
#![allow(dead_code)]

use chrono::NaiveDateTime;
use phalanx_domain::backtest::SummaryMetrics;
use phalanx_methodology::{Citation, CitationKind, Family, JsonValue, Methodology, Parameter, ParameterKind, Timeframe};
use phalanx_scoring::compose::SubmissionMode;
use phalanx_scoring::structural_risk::RiskFilterReport;
use phalanx_tournament::gate::GateInput;
use phalanx_tournament::sensitivity::SensitivityResult;

pub fn ts(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S")
        .unwrap_or_else(|_| panic!("bad timestamp: {s}"))
}

/// Build a minimal-but-valid SummaryMetrics that passes all tournament gates.
pub fn passing_summary() -> SummaryMetrics {
    use rust_decimal::Decimal;
    use std::str::FromStr;
    SummaryMetrics {
        initial_deposit: Decimal::from_str("10000.00").unwrap(),
        total_net_profit: Decimal::from_str("3142.55").unwrap(),
        gross_profit: Decimal::from_str("9876.40").unwrap(),
        gross_loss: Decimal::from_str("-6733.85").unwrap(),
        profit_factor: None,
        expected_payoff: None,
        absolute_drawdown: Decimal::from_str("412.30").unwrap(),
        maximal_drawdown_abs: Decimal::from_str("1247.85").unwrap(),
        maximal_drawdown_pct: 10.42,
        relative_drawdown_pct: 10.42,
        relative_drawdown_abs: Decimal::from_str("1247.85").unwrap(),
        sharpe_ratio: None,
        total_trades: 250,
        modelling_quality_pct: 99.0,
        symbol: "XAUUSD".into(),
        period_label: "H1".into(),
        period_start: ts("2020-01-01T00:00:00"),
        period_end: ts("2024-12-31T00:00:00"),
        spread_label: "Current (20)".into(),
    }
}

/// Build a minimal Methodology with N parameters.
pub fn methodology_with_n_params(n: usize) -> Methodology {
    let parameters: Vec<Parameter> = (0..n)
        .map(|i| Parameter {
            name: format!("param_{i}"),
            kind: ParameterKind::Int,
            default: JsonValue(serde_json::json!(10)),
            min: None,
            max: None,
            values: None,
            description: None,
        })
        .collect();

    Methodology {
        schema_version: 1,
        id: "test-methodology".into(),
        name: "Test Methodology".into(),
        family: Family::Donchian,
        description: "Test methodology for unit tests".into(),
        symbols: vec!["XAUUSD".into()],
        timeframes: vec![Timeframe::H1],
        parameters,
        template: "test-methodology.v1.tera".into(),
        citations: vec![Citation {
            title: "Test".into(),
            url: "https://example.com".into(),
            author: None,
            kind: Some(CitationKind::Article),
        }],
        risk_hints: None,
    }
}

/// Build a passing TournamentMode SubmissionMode.
pub fn tournament_mode(summary: &SummaryMetrics) -> SubmissionMode {
    SubmissionMode::Tournament {
        is_window: (summary.period_start, summary.period_start + chrono::Duration::days(730)),
        oos_window: (summary.period_start + chrono::Duration::days(730), summary.period_end),
        oos_drop_ratio: 0.1,
    }
}

/// Build a passing SensitivityResult (Phase 4 stub).
pub fn passing_sensitivity() -> SensitivityResult {
    SensitivityResult {
        baseline_score: 0.85,
        perturbations: vec![],
        tolerance_pct: 10.0,
        holds: true,
    }
}

/// Build a passing RiskFilterReport (Plan 02-02 type: checks Vec, not violations Vec).
pub fn passing_filter() -> RiskFilterReport {
    RiskFilterReport {
        passed: true,
        checks: vec![],
    }
}

/// Build a full GateInput that passes all gates.
pub fn passing_gate_input<'a>(
    methodology: &'a Methodology,
    summary: &'a SummaryMetrics,
    mode: &'a SubmissionMode,
    locked_symbols: &'a [String],
    structural_filter: &'a RiskFilterReport,
    sensitivity: &'a SensitivityResult,
) -> GateInput<'a> {
    GateInput {
        methodology,
        summary,
        mode,
        locked_symbols,
        modelling_quality_floor_pct: 90.0,
        free_parameter_cap: 5,
        free_parameter_override: false,
        structural_filter,
        sensitivity,
    }
}
