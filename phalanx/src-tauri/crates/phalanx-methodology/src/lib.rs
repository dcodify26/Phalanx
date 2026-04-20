//! Methodology registry: YAML loader + JSON Schema validator + forward
//! migration mechanism.
//!
//! Plan 00-03 (Phase 0) freezes the schema at `schema_version: 1` and
//! ships:
//!   - the bundled `methodologies/_schema.v1.json` (compile-time embedded
//!     via `include_str!` in `validator.rs`)
//!   - the `MethodologyValidator` (jsonschema 0.18, Draft 2020-12)
//!   - a typed `Methodology` struct (post-validation deserialize target)
//!   - the `migrate_to_current` forward-migration shape (v=1 arm + atomic
//!     `rewrite_file` helper) — Phase 2's first schema bump only adds an
//!     arm and a `migrate_v1_to_v2` function.
//!
//! Phase 2 builds the registry, the in-app editor, validation messaging
//! UX, and the additional starter methodologies on top of this layer.

#![forbid(unsafe_code)]

pub mod editor;
pub mod error;
pub mod migrate;
pub mod model;
pub mod registry;
pub mod validator;

pub use editor::save_atomic;
pub use error::MethodologyError;
pub use migrate::{migrate_to_current, rewrite_file};
pub use model::{
    Citation, CitationKind, DrawdownPct, Family, JsonValue, Methodology, Parameter, ParameterKind,
    RiskHints, Timeframe, TradesPerMonth,
};
pub use registry::MethodologyRegistry;
pub use validator::MethodologyValidator;
