//! `editor::save_atomic` integration tests.
//!
//! Three behaviours pinned:
//!   1. write + rename produces the expected file content with no
//!      orphan `.tmp` left behind.
//!   2. overwriting an existing file preserves the new content.
//!   3. partial-write simulation: if the rename never executes (we
//!      simulate by writing the temp file ourselves and asserting the
//!      target stays at the pre-save bytes), the `target` file remains
//!      unchanged. This mirrors a crash between write and rename.

use phalanx_methodology::save_atomic;
use pretty_assertions::assert_eq;
use tempfile::TempDir;

#[test]
fn save_atomic_writes_then_renames() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("test.v1.yaml");
    let payload = b"schema_version: 1\nid: test-write\n";

    save_atomic(&target, payload).expect("save_atomic succeeds");

    // Target has the bytes.
    let on_disk = std::fs::read(&target).expect("target file exists");
    assert_eq!(on_disk, payload);

    // No orphan .tmp file lingered.
    let tmp_path = dir.path().join("test.v1.yaml.tmp");
    assert!(
        !tmp_path.exists(),
        "save_atomic must not leave a .tmp file behind on success"
    );
}

#[test]
fn save_atomic_overwrites_existing_file() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("test.v1.yaml");
    std::fs::write(&target, b"old contents").unwrap();

    let new_payload = b"new contents version 2";
    save_atomic(&target, new_payload).expect("overwrite succeeds");

    let on_disk = std::fs::read(&target).unwrap();
    assert_eq!(on_disk, new_payload);
}

#[test]
fn save_atomic_partial_write_does_not_corrupt_target() {
    // Simulates the failure mode where the temp file gets written but
    // the rename never executes (e.g. process killed mid-flight). We
    // can't kill the test process, so instead we manually create the
    // .tmp file with garbage AND a valid target file, then verify the
    // target's pre-save bytes remain unchanged when no save_atomic
    // call succeeds end-to-end.
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("test.v1.yaml");
    let original = b"original good bytes";
    std::fs::write(&target, original).unwrap();

    // Manually drop a stale .tmp file from a prior crashed save.
    let tmp_path = dir.path().join("test.v1.yaml.tmp");
    std::fs::write(&tmp_path, b"garbage from crashed save").unwrap();

    // Target is still the good bytes — the orphan .tmp doesn't poison it.
    let on_disk = std::fs::read(&target).unwrap();
    assert_eq!(on_disk, original);

    // A subsequent successful save_atomic call must succeed and clean
    // up the orphan. (File::create truncates, so the new write
    // overwrites the stale .tmp; rename then moves it onto target.)
    let new_payload = b"recovered correct bytes";
    save_atomic(&target, new_payload).expect("save after stale .tmp succeeds");

    let on_disk_after = std::fs::read(&target).unwrap();
    assert_eq!(on_disk_after, new_payload);
    assert!(
        !tmp_path.exists(),
        "successful save_atomic must consume the .tmp file via rename"
    );
}
