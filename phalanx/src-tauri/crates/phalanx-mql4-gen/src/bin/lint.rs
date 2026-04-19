//! Look-ahead lint binary — Phase 0 stub.
//!
//! Phase 3 will implement the full forbidden-token AST scan against the
//! checked-in `templates/mql4/*.tera` set. The forbidden tokens are the
//! ones that read the *current, unconfirmed* bar inside signal-evaluation
//! logic — using them produces an EA that "sees the future" in MT4's
//! Strategy Tester and silently inflates backtest scores. Reference:
//! 00-RESEARCH.md §1 ("look-ahead bias"), and the MQL4 generator pitfalls
//! in research/PITFALLS.md.
//!
//! Forbidden tokens (Phase 3 scope):
//!   Close[0], Open[0], High[0], Low[0],
//!   iClose(.., 0), iOpen(.., 0), iHigh(.., 0), iLow(.., 0),
//!   Bid, Ask, Volume[0]
//! when they appear inside the signal-evaluation block of a generated EA.
//!
//! Phase 0 ships the binary so the GitHub Actions `rust` job invokes it
//! from day one. Phase 3's first commit only needs to drop in the rules
//! body — no workflow changes required (QUAL-05 stays green throughout).

fn main() -> std::process::ExitCode {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "templates/mql4".into());
    let path = std::path::Path::new(&dir);

    if !path.exists() {
        // Expected in Phase 0 — no production templates exist yet.
        // Returning SUCCESS keeps CI green while Phase 1/2 finish their work.
        eprintln!(
            "lint: directory not found: {} (ok in Phase 0 — no templates yet)",
            dir
        );
        return std::process::ExitCode::SUCCESS;
    }

    let count = walk_tera(path);
    println!(
        "lint: scanned {count} .tera files (Phase 0 stub — no rules enforced yet)"
    );
    std::process::ExitCode::SUCCESS
}

fn walk_tera(p: &std::path::Path) -> usize {
    let mut n = 0usize;
    let Ok(entries) = std::fs::read_dir(p) else {
        return n;
    };
    for e in entries.flatten() {
        let path = e.path();
        if path.is_dir() {
            n += walk_tera(&path);
        } else if path.extension().and_then(|s| s.to_str()) == Some("tera") {
            n += 1;
        }
    }
    n
}
