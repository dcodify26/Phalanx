//! Rule correctness tests for phalanx-mql4-lint.
//!
//! Each of the 4 rules has a positive (0 findings) + negative (1 finding)
//! fixture pair, proving both the pass path and the exact rule_id emitted
//! on failure. CLI binary exit-code tests use tempfile::TempDir to stage
//! clean vs violating templates.

use std::path::Path;
use phalanx_mql4_lint::lint_template;

// ─── Rule: banned_tokens ────────────────────────────────────────────────────

#[test]
fn banned_tokens_positive_shift1() {
    // Close[1] is a closed bar — no look-ahead, should pass cleanly.
    let src = "double x = Close[1];";
    let findings = lint_template(src, Path::new("test.mq4"));
    assert!(
        findings.is_empty(),
        "Close[1] should produce no findings, got: {findings:?}"
    );
}

#[test]
fn banned_tokens_negative_close0() {
    // Close[0] reads the current unconfirmed bar — look-ahead bias.
    let src = "double x = Close[0];";
    let findings = lint_template(src, Path::new("test.mq4"));
    assert_eq!(findings.len(), 1, "Close[0] must produce exactly 1 finding, got: {findings:?}");
    assert_eq!(findings[0].rule_id, "banned_tokens", "wrong rule_id: {}", findings[0].rule_id);
}

#[test]
fn banned_tokens_negative_bid() {
    // Bid reads the live tick spread — look-ahead in backtests.
    let src = "double p = Bid;";
    let findings = lint_template(src, Path::new("test.mq4"));
    assert_eq!(findings.len(), 1, "Bid must produce exactly 1 finding, got: {findings:?}");
    assert_eq!(findings[0].rule_id, "banned_tokens", "wrong rule_id: {}", findings[0].rule_id);
}

// ─── Rule: shift_guard ──────────────────────────────────────────────────────

#[test]
fn shift_guard_positive_shift1() {
    // shift argument of 1 — closed bar, valid.
    let src = "double a = iATR(NULL, 0, 14, 1);";
    let findings = lint_template(src, Path::new("test.mq4"));
    assert!(
        findings.is_empty(),
        "iATR with shift=1 should produce no findings, got: {findings:?}"
    );
}

#[test]
fn shift_guard_negative_shift0() {
    // shift argument of 0 — current bar, look-ahead.
    let src = "double a = iATR(NULL, 0, 14, 0);";
    let findings = lint_template(src, Path::new("test.mq4"));
    assert_eq!(findings.len(), 1, "iATR with shift=0 must produce exactly 1 finding, got: {findings:?}");
    assert_eq!(findings[0].rule_id, "shift_guard", "wrong rule_id: {}", findings[0].rule_id);
}

// ─── Rule: ibarshift_zero ───────────────────────────────────────────────────

#[test]
fn ibarshift_zero_positive_time1() {
    // iBarShift with Time[1] — not a literal 0, valid.
    let src = "int s = iBarShift(Symbol(), PERIOD_H1, Time[1]);";
    let findings = lint_template(src, Path::new("test.mq4"));
    assert!(
        findings.is_empty(),
        "iBarShift(Time[1]) should produce no findings, got: {findings:?}"
    );
}

#[test]
fn ibarshift_zero_negative_literal0() {
    // iBarShift with literal 0 — searching for bar at time=0 (epoch) is wrong.
    let src = "int s = iBarShift(Symbol(), PERIOD_H1, 0);";
    let findings = lint_template(src, Path::new("test.mq4"));
    assert_eq!(findings.len(), 1, "iBarShift(0) must produce exactly 1 finding, got: {findings:?}");
    assert_eq!(findings[0].rule_id, "ibarshift_zero", "wrong rule_id: {}", findings[0].rule_id);
}

// ─── Rule: ordersend_sl ─────────────────────────────────────────────────────

#[test]
fn ordersend_sl_positive_explicit_sl() {
    // OrderSend with explicit non-zero stoploss (sl_price) — valid.
    // Note: uses `entry_price` variable (not raw Bid/Ask) to avoid triggering banned_tokens.
    let src = r#"OrderSend(Symbol(), OP_BUY, 0.1, entry_price, 3, sl_price, tp_price, "c", 8000001, 0, clrBlue);"#;
    let findings = lint_template(src, Path::new("test.mq4"));
    assert!(
        findings.is_empty(),
        "OrderSend with sl_price should produce no findings, got: {findings:?}"
    );
}

#[test]
fn ordersend_sl_negative_zero_sl() {
    // OrderSend with stoploss=0.0 (6th positional arg, 0-based index 5) — rejected.
    // Note: uses `entry_price` variable to isolate the ordersend_sl rule.
    // Exactly 1 finding expected: the ordersend_sl rule (not banned_tokens).
    let src = r#"OrderSend(Symbol(), OP_BUY, 0.1, entry_price, 3, 0.0, tp_price, "c", 8000001, 0, clrBlue);"#;
    let findings = lint_template(src, Path::new("test.mq4"));
    assert_eq!(findings.len(), 1, "OrderSend with sl=0.0 must produce exactly 1 finding, got: {findings:?}");
    assert_eq!(findings[0].rule_id, "ordersend_sl", "wrong rule_id: {}", findings[0].rule_id);
}

// ─── CLI exit-code tests ─────────────────────────────────────────────────────

#[test]
fn cli_clean_template_exits_0() {
    use std::process::Command;
    use tempfile::TempDir;
    use std::fs;

    let dir = TempDir::new().unwrap();
    // Write a clean template with no violations.
    let template = dir.path().join("clean.tera");
    fs::write(&template, b"double a = iATR(NULL, 0, 14, 1);\n").unwrap();

    let bin = env!("CARGO_BIN_EXE_phalanx-mql4-lint");
    let status = Command::new(bin)
        .arg(dir.path())
        .status()
        .expect("failed to run lint binary");
    assert!(status.success(), "clean template must exit 0, got: {status}");
}

#[test]
fn cli_violating_template_exits_1() {
    use std::process::Command;
    use tempfile::TempDir;
    use std::fs;

    let dir = TempDir::new().unwrap();
    // Write a template with a Close[0] violation.
    let template = dir.path().join("violating.tera");
    fs::write(&template, b"double x = Close[0];\n").unwrap();

    let bin = env!("CARGO_BIN_EXE_phalanx-mql4-lint");
    let status = Command::new(bin)
        .arg(dir.path())
        .status()
        .expect("failed to run lint binary");
    assert!(!status.success(), "violating template must exit 1, got: {status}");
}

// ─── All bundled templates clean ─────────────────────────────────────────────

#[test]
fn all_bundled_templates_clean() {
    // Every placeholder .tera in phalanx/templates/mql4/ must produce 0 findings.
    // Empty stubs from Plan 02-01 are valid by definition. This is the build-time
    // agreement between schema-authors and template-authors (mirrors Plan 02-01's
    // assert_starter_methodology_valid pattern).
    let templates_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("templates")
        .join("mql4");

    if !templates_dir.exists() {
        // Tolerate missing dir in test environments where templates/ isn't available
        return;
    }

    let mut scanned = 0usize;
    let mut all_findings = Vec::new();

    fn walk(p: &std::path::Path, scanned: &mut usize, findings: &mut Vec<String>) {
        if p.is_file() {
            if p.extension().and_then(|s| s.to_str()) == Some("tera") {
                let src = std::fs::read_to_string(p).unwrap_or_default();
                let f = lint_template(&src, p);
                for finding in &f {
                    findings.push(format!("{finding}"));
                }
                *scanned += 1;
            }
            return;
        }
        if let Ok(rd) = std::fs::read_dir(p) {
            for e in rd.flatten() {
                walk(&e.path(), scanned, findings);
            }
        }
    }

    walk(&templates_dir, &mut scanned, &mut all_findings);

    assert!(
        all_findings.is_empty(),
        "bundled templates must be lint-clean; {scanned} scanned, findings:\n{}",
        all_findings.join("\n")
    );
}
