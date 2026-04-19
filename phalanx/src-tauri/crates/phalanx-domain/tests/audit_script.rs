//! COMPL-03 — `audit-no-live-paths.ps1` regression-detection test.
//!
//! Plants a `cfg(feature = "live_unsafe")` source file in a tempdir,
//! copies the audit script in, and invokes pwsh (or the host
//! `powershell.exe` fallback) against it. Asserts non-zero exit code.
//!
//! This is the falsifying test for the audit script: a script that
//! always exits 0 would be useless. Pairs with the live-repo green
//! invocation in CI.
//!
//! Marked `#[ignore]` so dev environments without `pwsh` (or
//! `powershell`) installed don't break `cargo nextest`. CI windows-latest
//! has `pwsh` preinstalled — runs via `cargo test -- --ignored`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Locate the audit script in the workspace.
///
/// `CARGO_MANIFEST_DIR` for this crate is `<repo>/phalanx/src-tauri/
/// crates/phalanx-domain`, so the script lives 3 levels up at
/// `<repo>/phalanx/scripts/audit-no-live-paths.ps1`.
fn audit_script_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("scripts")
        .join("audit-no-live-paths.ps1")
}

/// Locate the PowerShell executable. Prefer `pwsh` (PS 7+) which is what
/// CI windows-latest has; fall back to `powershell.exe` (PS 5.1) which
/// is the only one available on stock Win 11 dev boxes.
fn locate_powershell() -> Option<String> {
    for candidate in ["pwsh", "pwsh.exe", "powershell", "powershell.exe"] {
        if Command::new(candidate)
            .arg("-Command")
            .arg("exit 0")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(candidate.to_string());
        }
    }
    None
}

fn invoke_audit_in(dir: &Path, script_local: &Path) -> std::process::ExitStatus {
    let pwsh = locate_powershell().expect("no pwsh / powershell.exe found on PATH");
    let output = Command::new(pwsh)
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-File")
        .arg(script_local)
        .current_dir(dir)
        .output()
        .expect("failed to invoke audit script");
    eprintln!(
        "audit stdout:\n{}\naudit stderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    output.status
}

#[test]
#[ignore = "Requires pwsh or powershell.exe; CI runs via `cargo test -- --ignored` on windows-latest"]
fn audit_script_exits_nonzero_on_planted_live_unsafe_feature() {
    let script = audit_script_path();
    assert!(
        script.exists(),
        "audit script not found at {} — did Plan 00-04 land?",
        script.display(),
    );

    let temp = tempfile::tempdir().expect("create tempdir");

    // Mirror the layout the audit script searches: src-tauri/src/.
    let src_dir = temp.path().join("src-tauri").join("src");
    fs::create_dir_all(&src_dir).expect("create src-tauri/src");

    // Plant the regression: a Rust source file containing the forbidden
    // `cfg(feature = "live_unsafe")` pattern.
    fs::write(
        src_dir.join("regression.rs"),
        "// Planted regression for COMPL-03 audit test.\n\
         #[cfg(feature = \"live_unsafe\")]\n\
         fn should_never_compile() {}\n",
    )
    .expect("write planted regression");

    // Copy the audit script into the tempdir at scripts/.
    let scripts_dir = temp.path().join("scripts");
    fs::create_dir_all(&scripts_dir).expect("create scripts dir");
    let script_local = scripts_dir.join("audit-no-live-paths.ps1");
    fs::copy(&script, &script_local).expect("copy audit script");

    // Invoke and assert non-zero exit.
    let status = invoke_audit_in(temp.path(), &script_local);
    assert!(
        !status.success(),
        "audit script must exit non-zero on planted live_unsafe pattern; got {status:?}",
    );
}

#[test]
#[ignore = "Requires pwsh or powershell.exe; CI runs via `cargo test -- --ignored` on windows-latest"]
fn audit_script_exits_zero_on_clean_tree() {
    let script = audit_script_path();
    assert!(
        script.exists(),
        "audit script not found at {}",
        script.display(),
    );

    let temp = tempfile::tempdir().expect("create tempdir");
    let src_dir = temp.path().join("src-tauri").join("src");
    fs::create_dir_all(&src_dir).expect("create src-tauri/src");
    fs::write(
        src_dir.join("clean.rs"),
        "// No forbidden patterns here.\nfn benign() {}\n",
    )
    .expect("write clean source");

    let scripts_dir = temp.path().join("scripts");
    fs::create_dir_all(&scripts_dir).expect("create scripts dir");
    let script_local = scripts_dir.join("audit-no-live-paths.ps1");
    fs::copy(&script, &script_local).expect("copy audit script");

    let status = invoke_audit_in(temp.path(), &script_local);
    assert!(
        status.success(),
        "audit script must exit zero on clean tree; got {status:?}",
    );
}
