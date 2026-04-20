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
    // Plan 03-02 updated symbols to [XAUUSD, GBPJPY] per TOURN-04 default symbols.
    assert_eq!(m.symbols, vec!["XAUUSD".to_string(), "GBPJPY".to_string()]);
    // Plan 03-02 added channel_period, atr_period, atr_mult, risk_pct, entry_shift (5 params)
    assert_eq!(m.parameters.len(), 5);
    assert_eq!(m.parameters[0].name, "channel_period");
    assert_eq!(m.parameters[0].kind, ParameterKind::Int);
    assert_eq!(m.parameters[4].name, "entry_shift");
    assert_eq!(m.parameters[4].kind, ParameterKind::ShiftLiteral);
    assert_eq!(m.citations.len(), 2);  // original turtle-trading + investopedia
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

// ─── Plan 02-01 Task 2: per-starter-methodology validation ─────────────
//
// Defense in depth — every starter methodology must validate against the
// FROZEN schema at build time. If a future schema author drifts the
// schema OR a methodology author drifts a YAML field, this catches the
// mismatch before the runtime smoke check fires. Same `include_str!`
// pattern as `sample_validates`.

const SMC_ORDER_BLOCKS: &str =
    include_str!("../../../../methodologies/smc-order-blocks.v1.yaml");
const ICT_SILVER_BULLET: &str =
    include_str!("../../../../methodologies/ict-silver-bullet.v1.yaml");
const MALAYSIAN_SNR_MTF_TL: &str =
    include_str!("../../../../methodologies/malaysian-snr-mtf-tl.v1.yaml");
const WYCKOFF_SPRING_UPTHRUST: &str =
    include_str!("../../../../methodologies/wyckoff-spring-upthrust.v1.yaml");
const BOLLINGER_MEAN_REVERSION: &str =
    include_str!("../../../../methodologies/bollinger-mean-reversion.v1.yaml");
const EMA_RIBBON_TREND: &str =
    include_str!("../../../../methodologies/ema-ribbon-trend.v1.yaml");
const HARMONIC_BAT_PATTERN: &str =
    include_str!("../../../../methodologies/harmonic-bat-pattern.v1.yaml");

fn templates_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("templates")
        .join("mql4")
}

fn assert_starter_methodology_valid(
    yaml: &str,
    expected_id: &str,
    expected_template: &str,
    expected_family: Family,
) {
    let v = validator();
    let m = v
        .validate(yaml)
        .unwrap_or_else(|e| panic!("starter '{expected_id}' must validate: {e}"));
    assert_eq!(m.id, expected_id);
    assert_eq!(m.template, expected_template);
    assert_eq!(m.family, expected_family);
    assert_eq!(m.schema_version, 1);
    // Free-parameter cap (TOURN-08 default — methodologies must keep ≤5
    // parameters without an override flag; starters all stay under).
    assert!(
        m.parameters.len() <= 5,
        "starter '{expected_id}' has {} parameters, max 5 without override",
        m.parameters.len()
    );
    assert!(
        !m.citations.is_empty(),
        "starter '{expected_id}' must have at least one citation",
    );
    // Template existence — Phase 3 generator depends on this.
    v.assert_template_exists(&m, &templates_dir())
        .unwrap_or_else(|e| panic!("starter '{expected_id}' .tera missing: {e}"));
}

#[test]
fn smc_order_blocks_validates() {
    assert_starter_methodology_valid(
        SMC_ORDER_BLOCKS,
        "smc-order-blocks",
        "smc-order-blocks.v1.tera",
        Family::Smc,
    );
}

#[test]
fn ict_silver_bullet_validates() {
    assert_starter_methodology_valid(
        ICT_SILVER_BULLET,
        "ict-silver-bullet",
        "ict-silver-bullet.v1.tera",
        Family::Ict,
    );
}

#[test]
fn malaysian_snr_mtf_tl_validates() {
    assert_starter_methodology_valid(
        MALAYSIAN_SNR_MTF_TL,
        "malaysian-snr-mtf-tl",
        "malaysian-snr-mtf-tl.v1.tera",
        Family::SnrMtfTl,
    );
}

#[test]
fn wyckoff_spring_upthrust_validates() {
    assert_starter_methodology_valid(
        WYCKOFF_SPRING_UPTHRUST,
        "wyckoff-spring-upthrust",
        "wyckoff-spring-upthrust.v1.tera",
        Family::Wyckoff,
    );
}

#[test]
fn bollinger_mean_reversion_validates() {
    assert_starter_methodology_valid(
        BOLLINGER_MEAN_REVERSION,
        "bollinger-mean-reversion",
        "bollinger-mean-reversion.v1.tera",
        Family::BollingerMr,
    );
}

#[test]
fn ema_ribbon_trend_validates() {
    assert_starter_methodology_valid(
        EMA_RIBBON_TREND,
        "ema-ribbon-trend",
        "ema-ribbon-trend.v1.tera",
        Family::EmaRibbon,
    );
}

#[test]
fn harmonic_bat_pattern_validates() {
    assert_starter_methodology_valid(
        HARMONIC_BAT_PATTERN,
        "harmonic-bat-pattern",
        "harmonic-bat-pattern.v1.tera",
        Family::Harmonic,
    );
}

// ─── Plan 03-01 Task 1: shift_literal schema tests ──────────────────────────

/// A methodology YAML with `kind: shift_literal, default: 1, min: 1` must pass validation.
#[test]
fn shift_literal_accepts_valid_value() {
    let yaml = r#"
schema_version: 1
id: shift-test-valid
name: Shift Literal Valid Test
family: donchian
description: Tests that shift_literal with a valid integer default is accepted.
symbols: [EURUSD]
timeframes: [H1]
parameters:
  - name: entry_shift
    kind: shift_literal
    default: 1
    min: 1
template: shift-test-valid.v1.tera
citations:
  - title: "Test citation"
    url: "https://example.com"
"#;
    let v = validator();
    v.validate(yaml)
        .expect("shift_literal with default=1, min=1 must pass validation");
}

/// A methodology YAML with `kind: shift_literal, default: 0` (below min=1) must fail validation.
/// The error must reference the `parameters` JSON pointer.
#[test]
fn shift_literal_rejects_below_min() {
    let yaml = r#"
schema_version: 1
id: shift-test-below-min
name: Shift Literal Below Min Test
family: donchian
description: Tests that shift_literal with default=0 is rejected.
symbols: [EURUSD]
timeframes: [H1]
parameters:
  - name: entry_shift
    kind: shift_literal
    default: 0
    min: 1
template: shift-test-below-min.v1.tera
citations:
  - title: "Test citation"
    url: "https://example.com"
"#;
    let v = validator();
    let err = v
        .validate(yaml)
        .expect_err("shift_literal with default=0 must fail validation (min=1)");
    match err {
        MethodologyError::SchemaViolation(messages) => {
            let combined = messages.join(" | ");
            assert!(
                combined.contains("parameters"),
                "error must reference /parameters JSON pointer; got: {combined}"
            );
        }
        other => panic!("expected SchemaViolation, got: {other:?}"),
    }
}

/// A methodology YAML with `kind: shift_literal, default: 1.5` (non-integer) must fail.
#[test]
fn shift_literal_rejects_float_default() {
    let yaml = r#"
schema_version: 1
id: shift-test-float
name: Shift Literal Float Test
family: donchian
description: Tests that shift_literal with a float default is rejected (integer-only).
symbols: [EURUSD]
timeframes: [H1]
parameters:
  - name: entry_shift
    kind: shift_literal
    default: 1.5
template: shift-test-float.v1.tera
citations:
  - title: "Test citation"
    url: "https://example.com"
"#;
    let v = validator();
    let err = v
        .validate(yaml)
        .expect_err("shift_literal with default=1.5 must fail validation (integer-only)");
    match err {
        MethodologyError::SchemaViolation(_) => {
            // Correct — schema rejected the float default
        }
        other => panic!("expected SchemaViolation, got: {other:?}"),
    }
}
