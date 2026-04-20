//! Typed Methodology struct mirroring `_schema.v1.json`.
//!
//! Per RESEARCH §3.2, the schema is the source of truth — these structs
//! are the deserialization target after the JSONSchema validator has
//! already proven the YAML conforms. So we DON'T derive `JsonSchema`
//! here (and don't depend on `schemars`); drift between the two is
//! caught by the schema validation tests.

use serde::{Deserialize, Serialize};

/// Free-form JSON value used for `Parameter::default` + `Parameter::values`.
///
/// Wraps `serde_json::Value` because specta's built-in `serde_json::Value`
/// impl emits a recursive `Value` / `Vec<Value>` enum on the TS side
/// but doesn't generate the `Value` named type itself, breaking
/// `pnpm tsc --noEmit`.
///
/// **Wire format:** custom `Serialize`/`Deserialize` round-trip the
/// inner JSON `Value` through a JSON-serialised STRING. On Rust-to-Rust
/// the existing YAML fixtures keep working through the alternative
/// `from_value`/`from_serde_json` constructors. On the IPC wire the
/// payload is a `string` (typed as such on the TS side via specta's
/// String definition delegation). The editor's Form mode parses via
/// `JSON.parse` after consulting the sibling `kind:` field (int/float/
/// bool/enum) per the schema for the expected shape.
///
/// This trades the ergonomic on-Rust serde transparency for typing
/// honesty on the TS side. Phase 2's editor is the only consumer;
/// one `JSON.parse` per parameter is negligible.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonValue(pub serde_json::Value);

impl From<serde_json::Value> for JsonValue {
    fn from(v: serde_json::Value) -> Self {
        Self(v)
    }
}

impl From<JsonValue> for serde_json::Value {
    fn from(v: JsonValue) -> Self {
        v.0
    }
}

impl Serialize for JsonValue {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Round-trip through a JSON string so the wire shape is uniform
        // regardless of what's inside (number, bool, array, etc.).
        let s =
            serde_json::to_string(&self.0).map_err(serde::ser::Error::custom)?;
        serializer.serialize_str(&s)
    }
}

impl<'de> Deserialize<'de> for JsonValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        // Two-phase: try as a string (the IPC path), fall back to the
        // raw serde_json::Value path (the YAML loader path). YAML lexes
        // numbers/bools/etc. directly without going through a string,
        // so the validator's serde_json::from_value path needs the
        // structural form too.
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = JsonValue;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(
                    f,
                    "a JSON-encoded string (IPC) or a raw JSON value (YAML)"
                )
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<JsonValue, E> {
                let parsed: serde_json::Value =
                    serde_json::from_str(v).map_err(serde::de::Error::custom)?;
                Ok(JsonValue(parsed))
            }
            fn visit_string<E: serde::de::Error>(
                self,
                v: String,
            ) -> Result<JsonValue, E> {
                self.visit_str(&v)
            }
            fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<JsonValue, E> {
                Ok(JsonValue(serde_json::Value::Bool(v)))
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<JsonValue, E> {
                Ok(JsonValue(serde_json::json!(v)))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<JsonValue, E> {
                Ok(JsonValue(serde_json::json!(v)))
            }
            fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<JsonValue, E> {
                Ok(JsonValue(serde_json::json!(v)))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<JsonValue, A::Error> {
                let mut items: Vec<serde_json::Value> = Vec::new();
                while let Some(item) = seq.next_element::<serde_json::Value>()? {
                    items.push(item);
                }
                Ok(JsonValue(serde_json::Value::Array(items)))
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<JsonValue, A::Error> {
                let mut obj = serde_json::Map::new();
                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    obj.insert(k, v);
                }
                Ok(JsonValue(serde_json::Value::Object(obj)))
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<JsonValue, E> {
                Ok(JsonValue(serde_json::Value::Null))
            }
            fn visit_none<E: serde::de::Error>(self) -> Result<JsonValue, E> {
                Ok(JsonValue(serde_json::Value::Null))
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

impl specta::Type for JsonValue {
    fn definition(types: &mut specta::Types) -> specta::datatype::DataType {
        <String as specta::Type>::definition(types)
    }
}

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
    #[serde(default)]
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
    pub default: JsonValue,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub values: Option<Vec<JsonValue>>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum ParameterKind {
    Int,
    Float,
    Bool,
    Enum,
    /// A variable that flows into an MQL4 `shift` position. The methodology
    /// JSON Schema enforces `integer-only + min >= 1` at validation time,
    /// preventing Tera template authors from piping a free-form string or
    /// float into a shift slot. v1 ADD-ONLY extension per CONTEXT.md
    /// §Decisions (Phase 0 FROZEN-schema contract preserved — schema_version
    /// stays at 1). Defined in Plan 03-01 Task 1.
    ShiftLiteral,
}

/// Public-source citation. The HoF + Methodology Editor surface these
/// so users (and Compliance) can audit where a methodology came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct Citation {
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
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
    #[serde(default)]
    pub expected_trades_per_month: Option<TradesPerMonth>,
    #[serde(default)]
    pub expected_drawdown_pct: Option<DrawdownPct>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct TradesPerMonth {
    #[serde(default)]
    pub min: Option<i64>,
    #[serde(default)]
    pub max: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct DrawdownPct {
    #[serde(default)]
    pub max: Option<f64>,
}
