//! Typed Methodology struct mirroring `_schema.v1.json`.
//!
//! Per RESEARCH §3.2, the schema is the source of truth — these structs
//! are the deserialization target after the JSONSchema validator has
//! already proven the YAML conforms. So we DON'T derive `JsonSchema`
//! here (and don't depend on `schemars`); drift between the two is
//! caught by the schema validation tests.

use serde::{Deserialize, Serialize};

/// Top-level methodology document. After `MethodologyValidator::validate`
/// returns Ok, every field below is guaranteed to satisfy the schema's
/// constraints (length bounds, enum values, regex patterns, etc.) — the
/// Rust types intentionally use plain strings + Vec to keep the layer
/// thin; downstream consumers can rely on the validator's contract.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct Methodology {
    pub schema_version: u64,
    pub id: String,
    pub name: String,
    pub family: Family,
    pub description: String,
    pub symbols: Vec<String>,
    pub timeframes: Vec<Timeframe>,
    pub parameters: Vec<Parameter>,
    pub template: String,
    pub citations: Vec<Citation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk_hints: Option<RiskHints>,
}

/// One of the 11 frozen methodology families. Variant order matches the
/// schema enum order — keep them in sync if you ever reshuffle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "kebab-case")]
pub enum Family {
    Smc,
    Ict,
    #[serde(rename = "snr-mtf-tl")]
    SnrMtfTl,
    Wyckoff,
    Donchian,
    #[serde(rename = "bollinger-mr")]
    BollingerMr,
    #[serde(rename = "ema-ribbon")]
    EmaRibbon,
    Harmonic,
    #[serde(rename = "stat-arb")]
    StatArb,
    Engulfing,
    #[serde(rename = "gap-go")]
    GapGo,
}

/// MT4 timeframe whitelist. Schema enforces the same set; keep in lock-step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "UPPERCASE")]
pub enum Timeframe {
    M1,
    M5,
    M15,
    M30,
    H1,
    H4,
    D1,
    W1,
    Mn1,
}

/// One free parameter exposed to the generator + scorer. METHOD-04 caps
/// the parameter count in Tournament mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub name: String,
    pub kind: ParameterKind,
    /// Free-form default — schema does not constrain its type because
    /// `kind` determines the expected shape (int/float => number,
    /// bool => bool, enum => one of `values`).
    pub default: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum ParameterKind {
    Int,
    Float,
    Bool,
    Enum,
}

/// Public-source citation. The HoF + Methodology Editor surface these
/// so users (and Compliance) can audit where a methodology came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct Citation {
    pub title: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<CitationKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum CitationKind {
    Video,
    Book,
    Article,
    Pdf,
    Thread,
}

/// Optional authored hints about expected risk profile. The scorer can
/// flag a methodology that out-performs its expected_drawdown_pct as a
/// potential overfit canary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct RiskHints {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_trades_per_month: Option<TradesPerMonth>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_drawdown_pct: Option<DrawdownPct>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct TradesPerMonth {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct DrawdownPct {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
}
