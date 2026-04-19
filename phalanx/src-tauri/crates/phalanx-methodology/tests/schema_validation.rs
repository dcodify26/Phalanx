//! Build-time schema validation tests.
//!
//! These tests prove that the schema author and the sample author agreed
//! at *build time* — `include_str!` embeds both files into the test
//! binary. Drift between this and the runtime resource-resolved smoke
//! check (in `phalanx-app/src/lib.rs::bringup`) would indicate the
//! installer's bundle resource was corrupted or replaced post-build —
//! a defense-in-depth layer per RESEARCH §1.
//!
//! Test inventory (matches plan 00-03 Task 2):
//!   1. sample-validates                — golden path
//!   2. missing-required-field          — JSON Pointer at /family
//!   3. bad-family-enum                 — enum violation message
//!   4. template-pattern                — regex on template field
//!   5. additional-properties-rejected  — proves additionalProperties:false
//!   8. template-existence assertion    — assert_template_exists OK + Err

use std::path::PathBuf;

use phalanx_methodology::{Family, MethodologyError, MethodologyValidator, ParameterKind};
use pretty_assertions::assert_eq;

const SAMPLE_YAML: &str = include_str!(
    "../../../../methodologies/donchian-breakout-baseline.v1.yaml"
);

fn validator() -> MethodologyValidator {
    MethodologyValidator::from_embedded().expect("schema must compile from embedded source")
}

#[test]
fn sample_validates() {
    let v = validator();
    let m = v
        .validate(SAMPLE_YAML)
        .expect("bundled sample must validate against the schema");

    // Spot-check the typed deserialize covered every field surface.
    assert_eq!(m.schema_version, 1);
    assert_eq!(m.id, "donchian-breakout-baseline");
    assert_eq!(m.family, Family::Donchian);
    assert_eq!(m.template, "donchian-breakout-baseline.v1.tera");
    assert_eq!(m.symbols, vec!["XAUUSD".to_string(), "EURUSD".to_string()]);
    assert_eq!(m.parameters.len(), 2);
    assert_eq!(m.parameters[0].name, "lookback");
    assert_eq!(m.parameters[0].kind, ParameterKind::Int);
    assert_eq!(m.parameters[1].name, "risk_pct");
    assert_eq!(m.parameters[1].kind, ParameterKind::Float);
    assert_eq!(m.citations.len(), 1);
    assert!(m.risk_hints.is_some());
}

#[test]
fn missing_required_field_family() {
    // YAML with `family` removed; everything else valid. Must surface a
    // SchemaViolation whose Display includes some hint of the missing field.
    let yaml = r#"
schema_version: 1
id: missing-family
name: Missing Family Test
description: Test methodology with the family field removed.
symbols: [EURUSD]
timeframes: [H1]
parameters: []
template: missing-family.v1.tera
citations:
  - title: "Test citation"
    url: "https://example.com"
"#;
    let v = validator();
    let err = v
        .validate(yaml)
        .expect_err("missing `family` must fail validation");
    match err {
        MethodologyError::SchemaViolation(messages) => {
            let combined = messages.join(" | ");
            // jsonschema 0.18 reports "required" violations at the
            // parent path; the message itself names the missing key.
            assert!(
                combined.contains("family"),
                "error must mention the missing 'family' key; got: {combined}"
            );
        }
        other => panic!("expected SchemaViolation, got: {other:?}"),
    }
}

#[test]
fn bad_family_enum_value() {
    let yaml = r#"
schema_version: 1
id: bad-family
name: Bad Family Test
family: foo
description: Family is not one of the 11 known values.
symbols: [EURUSD]
timeframes: [H1]
parameters: []
template: bad-family.v1.tera
citations:
  - title: "Test citation"
    url: "https://example.com"
"#;
    let v = validator();
    let err = v
        .validate(yaml)
        .expect_err("`family: foo` must fail enum validation");
    match err {
        MethodologyError::SchemaViolation(messages) => {
            let combined = messages.join(" | ");
            assert!(
                combined.contains("/family"),
                "error must point to /family JSON Pointer; got: {combined}"
            );
            assert!(
                combined.to_lowercase().contains("enum")
                    || combined.contains("foo"),
                "error must reference the enum constraint; got: {combined}"
            );
        }
        other => panic!("expected SchemaViolation, got: {other:?}"),
    }
}

#[test]
fn template_pattern_rejects_non_tera() {
    let yaml = r#"
schema_version: 1
id: bad-template
name: Bad Template Test
family: donchian
description: Template references a non-.tera file — schema regex must reject.
symbols: [EURUSD]
timeframes: [H1]
parameters: []
template: bogus.txt
citations:
  - title: "Test citation"
    url: "https://example.com"
"#;
    let v = validator();
    let err = v
        .validate(yaml)
        .expect_err("`template: bogus.txt` must fail the .tera regex");
    match err {
        MethodologyError::SchemaViolation(messages) => {
            let combined = messages.join(" | ");
            assert!(
                combined.contains("/template"),
                "error must point to /template; got: {combined}"
            );
        }
        other => panic!("expected SchemaViolation, got: {other:?}"),
    }
}

#[test]
fn additional_properties_rejected() {
    // Top-level `mystery: 42` is not in the schema's properties list.
    // additionalProperties:false MUST surface this as a violation.
    let yaml = r#"
schema_version: 1
id: extra-field
name: Extra Field Test
family: donchian
description: Has an extra top-level field that the schema must reject.
symbols: [EURUSD]
timeframes: [H1]
parameters: []
template: extra-field.v1.tera
citations:
  - title: "Test citation"
    url: "https://example.com"
mystery: 42
"#;
    let v = validator();
    let err = v
        .validate(yaml)
        .expect_err("unknown top-level field must fail additionalProperties:false");
    match err {
        MethodologyError::SchemaViolation(messages) => {
            let combined = messages.join(" | ");
            assert!(
                combined.contains("mystery") || combined.to_lowercase().contains("additional"),
                "error must reference the unknown 'mystery' key; got: {combined}"
            );
        }
        other => panic!("expected SchemaViolation, got: {other:?}"),
    }
}

#[test]
fn assert_template_exists_ok_for_bundled_sample() {
    // The bundled sample's template field points to
    // `donchian-breakout-baseline.v1.tera`. We construct the absolute
    // path to the templates dir from CARGO_MANIFEST_DIR (this crate
    // lives at `phalanx/src-tauri/crates/phalanx-methodology/`), so
    // `../../../templates/mql4` lands at `phalanx/templates/mql4`.
    let v = validator();
    let m = v
        .validate(SAMPLE_YAML)
        .expect("bundled sample must validate");

    let templates_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("templates")
        .join("mql4");

    v.assert_template_exists(&m, &templates_dir)
        .expect("the bundled .tera file must exist on disk for the bundled sample");
}

#[test]
fn assert_template_exists_err_for_missing_file() {
    let v = validator();
    let mut m = v
        .validate(SAMPLE_YAML)
        .expect("bundled sample must validate");
    // Override the template field to point to something that doesn't
    // exist; assert_template_exists must surface TemplateMissing.
    m.template = "definitely-not-here.v1.tera".to_string();

    let templates_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("templates")
        .join("mql4");

    let err = v
        .assert_template_exists(&m, &templates_dir)
        .expect_err("missing template file must error");
    match err {
        MethodologyError::TemplateMissing { template, .. } => {
            assert_eq!(template, "definitely-not-here.v1.tera");
        }
        other => panic!("expected TemplateMissing, got: {other:?}"),
    }
}
