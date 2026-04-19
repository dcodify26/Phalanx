//! Forward-migration tests.
//!
//! Phase 0 ships only the v=1 passthrough arm and the catch-all that
//! returns `UnknownSchemaVersion`. These tests pin both behaviors so
//! Phase 2's first schema bump can extend the match arm without
//! breaking the contract.

use std::fs;

use phalanx_methodology::{migrate_to_current, rewrite_file, MethodologyError};
use pretty_assertions::assert_eq;
use tempfile::tempdir;

const SAMPLE_YAML: &str = include_str!(
    "../../../../methodologies/donchian-breakout-baseline.v1.yaml"
);

#[test]
fn v1_passthrough_yields_semantically_equal_yaml() {
    let migrated = migrate_to_current(SAMPLE_YAML).expect("v=1 must round-trip");

    // Re-parse both as serde_json::Value via serde_norway so semantic
    // equality is unaffected by key reordering during serialization.
    let original_value: serde_json::Value =
        serde_norway::from_str(SAMPLE_YAML).expect("original YAML parses");
    let migrated_value: serde_json::Value =
        serde_norway::from_str(&migrated).expect("migrated YAML parses");

    assert_eq!(original_value, migrated_value);
}

#[test]
fn unknown_schema_version_errors() {
    let yaml = r#"
schema_version: 9
id: future-version
name: Future Version Test
family: donchian
description: A YAML claiming a schema_version we don't know how to migrate.
symbols: [EURUSD]
timeframes: [H1]
parameters: []
template: future-version.v1.tera
citations:
  - title: "Test"
    url: "https://example.com"
"#;
    let err = migrate_to_current(yaml).expect_err("schema_version: 9 must fail");
    match err {
        MethodologyError::UnknownSchemaVersion(v) => assert_eq!(v, 9),
        other => panic!("expected UnknownSchemaVersion(9), got: {other:?}"),
    }
}

#[test]
fn rewrite_file_canonicalises_and_is_idempotent_on_second_run() {
    // First run: the human-authored YAML differs from serde_norway's
    // canonical form (key ordering, flow vs block style), so the file
    // is rewritten. Second run: input == migrate output, so the
    // no-op skip path triggers and the file is NOT rewritten.
    let dir = tempdir().expect("tempdir creates");
    let path = dir.path().join("methodology.yaml");
    fs::write(&path, SAMPLE_YAML).expect("write seed YAML");

    // Run 1: should canonicalise.
    rewrite_file(&path).expect("first migrate must succeed");
    let canonical = fs::read_to_string(&path).expect("read after first run");

    // Re-parse and confirm semantic equality with the original input —
    // canonicalisation must never lose information.
    let original_value: serde_json::Value =
        serde_norway::from_str(SAMPLE_YAML).expect("original YAML parses");
    let canonical_value: serde_json::Value =
        serde_norway::from_str(&canonical).expect("canonical YAML parses");
    assert_eq!(original_value, canonical_value);

    // Run 2: input is now in canonical form, so rewrite_file must skip.
    let mtime_before_run2 = fs::metadata(&path)
        .expect("stat before run 2")
        .modified()
        .expect("mtime before run 2");

    rewrite_file(&path).expect("second migrate must succeed");

    let after_run2 = fs::read_to_string(&path).expect("read after run 2");
    let mtime_after_run2 = fs::metadata(&path)
        .expect("stat after run 2")
        .modified()
        .expect("mtime after run 2");

    // No-op skip path: bytes unchanged AND mtime unchanged.
    assert_eq!(after_run2, canonical);
    assert_eq!(mtime_before_run2, mtime_after_run2);
}
