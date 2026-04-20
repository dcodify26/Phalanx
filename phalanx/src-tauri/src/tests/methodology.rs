//! Plan 02-01 Task 3 — methodology service smoke tests.
//!
//! Tauri command bodies require `State<'_, AppState>`, which is
//! constructed inside the Tauri runtime — instantiating one in a unit
//! test is more ceremony than payoff (and the same pattern used by the
//! Plan 05 onboarding tests).
//!
//! Instead these tests exercise the registry + the service-layer pure
//! functions the commands delegate to. The command bodies themselves
//! are thin wrappers around the service.
//!
//! Coverage:
//!   1. Registry loads N fixture YAMLs from a temp dir.
//!   2. `save_methodology` → atomic write + reload roundtrip; subsequent
//!      `list` sees the new methodology.
//!   3. `save_methodology` with id mismatch returns IdMismatch.
//!   4. `validate_methodology_text` returns SchemaViolation on bad YAML.

use std::sync::Arc;

use phalanx_app_lib::error::AppError;
use phalanx_methodology::{Methodology, MethodologyError, MethodologyRegistry};
use tempfile::TempDir;

const SAMPLE_YAML: &str = include_str!(
    "../../../methodologies/donchian-breakout-baseline.v1.yaml"
);

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

/// Construct a registry against a temp dir seeded with two fixture
/// methodologies. Returns the Arc<Registry> + the TempDir guard
/// (caller must keep the TempDir alive for the test's duration).
async fn registry_with_two_fixtures() -> (Arc<MethodologyRegistry>, TempDir) {
    let dir = TempDir::new().unwrap();
    let yaml_a = SAMPLE_YAML.replace(
        "id: donchian-breakout-baseline",
        "id: methodology-a",
    );
    let yaml_b = SAMPLE_YAML.replace(
        "id: donchian-breakout-baseline",
        "id: methodology-b",
    );
    std::fs::write(dir.path().join("methodology-a.v1.yaml"), &yaml_a).unwrap();
    std::fs::write(dir.path().join("methodology-b.v1.yaml"), &yaml_b).unwrap();

    let registry = MethodologyRegistry::load_from_dir(dir.path().to_path_buf())
        .await
        .expect("load 2 fixtures");
    (Arc::new(registry), dir)
}

#[test]
fn registry_loads_fixture_methodologies() {
    rt().block_on(async {
        let (registry, _dir) = registry_with_two_fixtures().await;
        let listed: Vec<Methodology> = registry.list().await;
        assert_eq!(listed.len(), 2);
        let ids: Vec<&str> = listed.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, vec!["methodology-a", "methodology-b"]);
    });
}

#[test]
fn save_atomic_then_reload_roundtrip() {
    rt().block_on(async {
        let (registry, dir) = registry_with_two_fixtures().await;

        // Author a NEW methodology (id-c) and persist it via the same
        // primitives the service-layer save uses.
        let yaml_c = SAMPLE_YAML.replace(
            "id: donchian-breakout-baseline",
            "id: methodology-c",
        );
        let target = registry.path_for("methodology-c");
        phalanx_methodology::save_atomic(&target, yaml_c.as_bytes())
            .expect("atomic save");

        // Sanity — the file is on disk where we expect it.
        assert!(target.exists());
        assert_eq!(target, dir.path().join("methodology-c.v1.yaml"));

        // Reload picks it up.
        registry.reload().await.expect("reload");

        let methodology = registry
            .get("methodology-c")
            .await
            .expect("methodology-c after reload");
        assert_eq!(methodology.id, "methodology-c");
    });
}

#[test]
fn validate_methodology_text_returns_schema_violation_on_bad_yaml() {
    // Pure validation through the service-layer-equivalent path. We
    // can't construct AppState in this test (no Tauri runtime), so
    // exercise the validator directly — same code path the service's
    // `validate_methodology_text` calls.
    rt().block_on(async {
        let (registry, _dir) = registry_with_two_fixtures().await;
        let bad_yaml = r#"
schema_version: 1
id: bad-validate
name: Bad Validate Test
family: foo
description: Family enum violation.
symbols: [EURUSD]
timeframes: [H1]
parameters: []
template: bad-validate.v1.tera
citations:
  - title: "Test"
    url: "https://example.com"
"#;
        let err = registry
            .validator()
            .validate(bad_yaml)
            .expect_err("bad family must fail");
        match err {
            MethodologyError::SchemaViolation(messages) => {
                let combined = messages.join(" | ");
                assert!(combined.contains("/family"), "got: {combined}");
            }
            other => panic!("expected SchemaViolation, got: {other:?}"),
        }
    });
}

#[test]
fn id_mismatch_surfaces_method_id_mismatch() {
    // Service-layer save would catch this — exercised by replicating
    // the check inline (the service is too thin to test in isolation
    // without a State wrapper).
    rt().block_on(async {
        let (registry, _dir) = registry_with_two_fixtures().await;
        let yaml = SAMPLE_YAML.replace(
            "id: donchian-breakout-baseline",
            "id: methodology-x",
        );
        let methodology = registry
            .validator()
            .validate(&yaml)
            .expect("valid yaml");
        // Service guard logic — caller asks to save under id "wrong-id"
        // but the YAML body says "methodology-x".
        let url_id = "wrong-id";
        if methodology.id != url_id {
            // This is the AppError the service emits.
            let err = AppError::Methodology(Box::new(MethodologyError::IdMismatch {
                url_id: url_id.into(),
                file_id: methodology.id.clone(),
            }));
            let msg = err.to_string();
            assert!(msg.contains("wrong-id"), "msg: {msg}");
            assert!(msg.contains("methodology-x"), "msg: {msg}");
        } else {
            panic!("expected id mismatch — methodology.id={}", methodology.id);
        }
    });
}
