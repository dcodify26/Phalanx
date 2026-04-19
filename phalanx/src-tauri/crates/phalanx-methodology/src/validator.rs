//! `MethodologyValidator` — JSON Schema (Draft 2020-12) validator wrapped
//! around the `jsonschema` crate, plus the schema-coupled YAML deserializer.
//!
//! Two-stage validation per RESEARCH §3.2:
//!   1. `serde_norway::from_str` -> `serde_json::Value` (YAML lex/parse)
//!   2. `JSONSchema::validate(&value)` (rule conformance)
//!   3. `serde_json::from_value::<Methodology>(value)` (typed deserialize)
//!
//! The schema is `include_str!`-bundled at compile time so the binary
//! cannot launch with a missing or replaced schema file; the runtime
//! resource-resolved smoke check in `lib.rs::bringup` separately proves
//! that the *bundled* sample YAML still validates against the *bundled*
//! schema (defense in depth, RESEARCH §1).

use std::path::Path;

use jsonschema::JSONSchema;
use serde_json::Value;

use crate::error::MethodologyError;
use crate::model::Methodology;

/// The frozen v1 schema, baked into the binary at compile time. The
/// 4-deep `..` chain lands at `phalanx/methodologies/_schema.v1.json`:
///   src/validator.rs -> src/.. -> .. -> .. -> .. -> methodologies/...
/// (i.e. crate -> crates -> src-tauri -> phalanx -> methodologies)
const SCHEMA_V1: &str =
    include_str!("../../../../methodologies/_schema.v1.json");

pub struct MethodologyValidator {
    schema: JSONSchema,
}

impl MethodologyValidator {
    /// Construct a validator from the embedded v1 schema. Compiles the
    /// JSON Schema at call time — cheap (microseconds) but call once
    /// at startup and reuse the validator across every methodology load.
    pub fn from_embedded() -> Result<Self, MethodologyError> {
        let value: Value = serde_json::from_str(SCHEMA_V1)?;
        let schema = JSONSchema::options()
            .with_draft(jsonschema::Draft::Draft202012)
            .compile(&value)
            .map_err(|e| MethodologyError::SchemaCompile(e.to_string()))?;
        Ok(Self { schema })
    }

    /// Validate a YAML methodology document against the schema, then
    /// deserialize into a typed `Methodology`.
    ///
    /// The `SchemaViolation` error variant carries pre-formatted
    /// "at <json-pointer>: <reason>" strings — the JSON Pointer path
    /// is the load-bearing piece of the error message, since it lets
    /// the Phase 2 Methodology Editor mark the offending YAML line.
    pub fn validate(&self, yaml_text: &str) -> Result<Methodology, MethodologyError> {
        let value: Value = serde_norway::from_str(yaml_text)?;
        if let Err(errors) = self.schema.validate(&value) {
            let formatted: Vec<String> = errors
                .map(|e| format!("at {}: {}", e.instance_path, e))
                .collect();
            return Err(MethodologyError::SchemaViolation(formatted));
        }
        Ok(serde_json::from_value(value)?)
    }

    /// Confirm the methodology's declared `template:` file actually
    /// exists in the given templates directory. The 1:1 binding shape
    /// is enforced by the schema's regex; this check enforces existence.
    ///
    /// Run this at startup for every methodology in the registry —
    /// missing-template should fail fast with a clear error, not
    /// surface as a Tera "template not found" later.
    pub fn assert_template_exists(
        &self,
        m: &Methodology,
        templates_dir: &Path,
    ) -> Result<(), MethodologyError> {
        let path = templates_dir.join(&m.template);
        if !path.is_file() {
            return Err(MethodologyError::TemplateMissing {
                template: m.template.clone(),
                dir: templates_dir.to_path_buf(),
            });
        }
        Ok(())
    }
}
