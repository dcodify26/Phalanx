//! `MethodologyRegistry` integration tests.
//!
//! Exercises load + reload + duplicate detection + lookup against on-disk
//! YAML fixtures. The bundled `donchian-breakout-baseline.v1.yaml` (Plan
//! 00-03) is the canonical happy-path fixture; the rest are spun up in
//! `tempdir()` so each test owns its inputs without polluting the
//! checked-in registry directory.

use std::path::PathBuf;

use phalanx_methodology::{Methodology, MethodologyError, MethodologyRegistry};
use pretty_assertions::assert_eq;
use tempfile::TempDir;

const SAMPLE_YAML: &str = include_str!(
    "../../../../methodologies/donchian-breakout-baseline.v1.yaml"
);

fn methodologies_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("methodologies")
}

#[tokio::test]
async fn load_from_dir_loads_donchian_baseline_from_methodologies() {
    // The real bundled directory has the Donchian baseline + the
    // _schema.v1.json sibling (which the registry must skip via the
    // `*.v1.yaml` filter). Asserting against the live directory means
    // a regression in the filter (e.g. the schema json starts loading
    // as a methodology) would fire here.
    let registry = MethodologyRegistry::load_from_dir(methodologies_dir())
        .await
        .expect("load_from_dir succeeds against the bundled directory");

    let donchian = registry
        .get("donchian-breakout-baseline")
        .await
        .expect("Donchian baseline must load from the bundled directory");

    assert_eq!(donchian.id, "donchian-breakout-baseline");
    assert_eq!(donchian.template, "donchian-breakout-baseline.v1.tera");
    assert_eq!(donchian.schema_version, 1);
}

#[tokio::test]
async fn load_from_dir_rejects_directory_with_duplicate_ids() {
    let dir = TempDir::new().unwrap();
    // Two files, same `id:` field. Filenames differ to satisfy the
    // filesystem; the registry's duplicate-detection looks at the
    // YAML body, not the filename.
    let a = dir.path().join("alpha.v1.yaml");
    let b = dir.path().join("beta.v1.yaml");
    std::fs::write(&a, SAMPLE_YAML).unwrap();
    std::fs::write(&b, SAMPLE_YAML).unwrap();

    let err = MethodologyRegistry::load_from_dir(dir.path().to_path_buf())
        .await
        .expect_err("two files with the same id must fail load");

    match err {
        MethodologyError::DuplicateId(id) => {
            assert_eq!(id, "donchian-breakout-baseline");
        }
        other => panic!("expected DuplicateId, got: {other:?}"),
    }
}

#[tokio::test]
async fn list_returns_sorted_by_id() {
    let dir = TempDir::new().unwrap();
    // Two distinct methodologies — same body, different `id:` so we
    // can assert sort order without authoring two full fixtures.
    let yaml_zebra: String = SAMPLE_YAML.replace(
        "id: donchian-breakout-baseline",
        "id: zebra-test",
    );
    let yaml_apple: String = SAMPLE_YAML.replace(
        "id: donchian-breakout-baseline",
        "id: apple-test",
    );
    std::fs::write(dir.path().join("zebra-test.v1.yaml"), &yaml_zebra).unwrap();
    std::fs::write(dir.path().join("apple-test.v1.yaml"), &yaml_apple).unwrap();

    let registry = MethodologyRegistry::load_from_dir(dir.path().to_path_buf())
        .await
        .expect("load 2 distinct methodologies");

    let listed: Vec<Methodology> = registry.list().await;
    let ids: Vec<&str> = listed.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, vec!["apple-test", "zebra-test"]);
}

#[tokio::test]
async fn get_returns_none_for_missing_id() {
    let registry = MethodologyRegistry::load_from_dir(methodologies_dir())
        .await
        .expect("load");
    let missing = registry.get("definitely-not-here").await;
    assert!(missing.is_none(), "missing id must return None");
}

#[tokio::test]
async fn reload_picks_up_new_file_added_after_initial_load() {
    let dir = TempDir::new().unwrap();
    // Start with one methodology.
    let yaml_first = SAMPLE_YAML.replace(
        "id: donchian-breakout-baseline",
        "id: reload-test-first",
    );
    std::fs::write(dir.path().join("reload-test-first.v1.yaml"), &yaml_first)
        .unwrap();

    let registry = MethodologyRegistry::load_from_dir(dir.path().to_path_buf())
        .await
        .expect("initial load");
    assert_eq!(registry.list().await.len(), 1);

    // Drop a second file in.
    let yaml_second = SAMPLE_YAML.replace(
        "id: donchian-breakout-baseline",
        "id: reload-test-second",
    );
    std::fs::write(dir.path().join("reload-test-second.v1.yaml"), &yaml_second)
        .unwrap();

    // Before reload — still 1.
    assert_eq!(registry.list().await.len(), 1);

    registry.reload().await.expect("reload succeeds");
    let listed = registry.list().await;
    assert_eq!(listed.len(), 2);
    assert!(listed.iter().any(|m| m.id == "reload-test-second"));
}

#[tokio::test]
async fn save_lock_for_returns_same_arc_for_same_id() {
    // Ensures the per-id save mutex is shared across calls — two
    // `save_lock_for("foo")` callers must see the same mutex (so the
    // second blocks while the first holds the lock).
    let registry = MethodologyRegistry::load_from_dir(methodologies_dir())
        .await
        .expect("load");
    let a = registry.save_lock_for("foo");
    let b = registry.save_lock_for("foo");
    assert!(std::sync::Arc::ptr_eq(&a, &b), "same id must share the mutex");

    let c = registry.save_lock_for("bar");
    assert!(
        !std::sync::Arc::ptr_eq(&a, &c),
        "different ids must have separate mutexes"
    );
}

#[tokio::test]
async fn path_for_returns_expected_layout() {
    let dir = TempDir::new().unwrap();
    let registry = MethodologyRegistry::load_from_dir(dir.path().to_path_buf())
        .await
        .expect("load empty dir");
    let path = registry.path_for("hello-world");
    assert_eq!(
        path,
        dir.path().join("hello-world.v1.yaml"),
        "path_for builds the canonical file location",
    );
}
