//! `RenderContext`, `TraderSpec`, and `EaMetadata` — the inputs to `render()`.
//!
//! All three types derive `Serialize` so they can be passed to Tera as a
//! context object via `tera::Context::from_serialize`.
//!
//! `TraderSpec.param_values` uses `BTreeMap` (not `HashMap`) so that the
//! key iteration order is deterministic. The trader-spec fingerprint
//! (`metadata.trader_spec_fingerprint`) is a SHA-256 of the canonicalised
//! JSON of `TraderSpec`; deterministic key order means the fingerprint
//! is stable across process restarts.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use phalanx_methodology::Methodology;

/// Full render context passed to `render()`. Tera receives this as its
/// template variable root — every field is accessible as e.g.
/// `{{ methodology.id }}` or `{{ metadata.magic_number }}`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderContext {
    pub methodology: Methodology,
    pub trader_spec: TraderSpec,
    pub metadata: EaMetadata,
}

/// Trader-specific overrides and identity. Serialised deterministically
/// (BTreeMap key order) so the fingerprint is stable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraderSpec {
    /// UUIDv7 identifying the trader persona.
    pub trader_id: String,
    /// Human-readable trader name (e.g. "Alice") — appears in EA filename.
    pub trader_name: String,
    /// Free-parameter overrides keyed by parameter name. BTreeMap guarantees
    /// deterministic JSON serialisation order → deterministic fingerprint.
    pub param_values: BTreeMap<String, serde_json::Value>,
}

/// Immutable provenance metadata emitted into the EA's header comment block.
/// All fields are set by the HOST layer (services/generate.rs) — the pure
/// renderer never calls SystemTime, env!, or a DB allocator.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EaMetadata {
    pub methodology_id: String,
    pub methodology_version: u64,
    /// SHA-256 hex digest of the canonicalised JSON of `TraderSpec`.
    pub trader_spec_fingerprint: String,
    /// `env!("CARGO_PKG_VERSION")` of `phalanx-mql4-gen`, set by caller.
    pub generator_version: String,
    /// References `SCORING_FORMULA_VERSION` const (currently 1).
    pub scoring_formula_version: u32,
    /// References `DISCLAIMER_VERSION` const (currently 1).
    pub disclaimer_version: i32,
    /// MT4 build this EA targets (forensic correlation on MT4 upgrades).
    pub mt4_build_target: u32,
    /// RFC 3339 UTC timestamp — caller injects (pure crate has no clock).
    pub generated_at: String,
    /// Magic number allocated by `phalanx-repository::magic_numbers` allocator.
    pub magic_number: i64,
}
