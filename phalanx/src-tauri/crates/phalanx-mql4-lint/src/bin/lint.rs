//! CI look-ahead lint binary for MQL4 `.tera` templates.
//!
//! Usage:
//!   cargo run -p phalanx-mql4-lint -- [dir]
//!
//! If `dir` is omitted, defaults to `phalanx/templates/mql4`.
//! Scans every `.tera` file recursively, prints findings to stderr
//! in Rust-diagnostic format, and exits:
//!   - 0 if no findings
//!   - 1 if any findings
//!
//! This binary replaces the Plan 00-01 stub at
//! `phalanx-mql4-gen/src/bin/lint.rs` (deleted in Plan 03-01 Task 2).

fn main() -> std::process::ExitCode {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "phalanx/templates/mql4".into());
    let path = std::path::Path::new(&dir);
    let mut total: usize = 0;
    let mut files_scanned: usize = 0;

    let entries = walkdir(path);
    for entry in &entries {
        let src = match std::fs::read_to_string(entry) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("lint: failed to read {}: {}", entry.display(), e);
                continue;
            }
        };
        files_scanned += 1;
        let findings = phalanx_mql4_lint::lint_template(&src, entry);
        for f in &findings {
            eprintln!("{}", f);
        }
        total += findings.len();
    }

    if total == 0 {
        println!("lint: scanned {files_scanned} template(s), no findings");
        std::process::ExitCode::SUCCESS
    } else {
        eprintln!("lint: {total} finding(s) in {files_scanned} template(s)");
        std::process::ExitCode::FAILURE
    }
}

fn walkdir(p: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    fn recurse(p: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        if !p.exists() {
            return;
        }
        if p.is_file() {
            if p.extension().and_then(|s| s.to_str()) == Some("tera") {
                out.push(p.to_path_buf());
            }
            return;
        }
        if let Ok(rd) = std::fs::read_dir(p) {
            for e in rd.flatten() {
                recurse(&e.path(), out);
            }
        }
    }
    recurse(p, &mut out);
    out.sort();
    out
}
