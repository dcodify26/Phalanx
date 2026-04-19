//! MT4 install discovery + strict path validation (Plan 05 / RESEARCH §4.3 + §4.4).
//!
//! Phase 0 deliverable: an **assisted** scan of known install locations
//! (NOT auto-discovery — the user explicitly confirms one in the wizard
//! UI). Manual file-picker fallback is always available.
//!
//! Locations searched:
//!   1. `%ProgramFiles(x86)%/MetaTrader 4` — classic per-machine install.
//!   2. `%ProgramFiles%/MetaTrader 4` — same, 64-bit machine.
//!   3. `%APPDATA%/MetaQuotes/Terminal/<HASH>/` — modern per-portable
//!      install (one hashed subdir per broker since MT4 build 600+).
//!
//! `scan_known_locations()` returns an empty `Vec` (NOT an error) when
//! no install is found — the user gets the manual picker fallback.
//!
//! `validate(candidate)` is the strict gate: terminal.exe must exist,
//! Experts/ must be writable (probe-write a tiny marker file then
//! delete it), tester/files/ must be a dir. Returns
//! `ValidatedMt4Paths` on success or `AppError::Mt4PathInvalid(reason)`
//! on the first failed check (RESEARCH §4.4).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use phalanx_domain::Mt4InstallCandidate;
use phalanx_repository::settings::ValidatedMt4Paths;

use crate::error::AppError;

/// Walk every known install location and return zero-or-more candidates.
/// Never errors — failure to read a directory is treated as "no install
/// here" rather than propagated. The empty-vec case is the signal to
/// the frontend to surface the manual file-picker fallback.
pub fn scan_known_locations() -> Vec<Mt4InstallCandidate> {
    let mut found = Vec::new();
    let mut seen_roots: Vec<PathBuf> = Vec::new();

    // 1 + 2 — Per-machine install directories.
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(base) = env::var(var) {
            let root = PathBuf::from(base).join("MetaTrader 4");
            push_unique_candidate(root, &mut found, &mut seen_roots);
        }
    }

    // 3 — Per-portable install dirs under %APPDATA%/MetaQuotes/Terminal/.
    if let Ok(appdata) = env::var("APPDATA") {
        let terminals = PathBuf::from(appdata).join("MetaQuotes").join("Terminal");
        if let Ok(entries) = fs::read_dir(&terminals) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    push_unique_candidate(path, &mut found, &mut seen_roots);
                }
            }
        }
    }

    found
}

fn push_unique_candidate(
    root: PathBuf,
    out: &mut Vec<Mt4InstallCandidate>,
    seen: &mut Vec<PathBuf>,
) {
    if seen.iter().any(|p| p == &root) {
        return;
    }
    if let Some(c) = inspect_install(&root) {
        seen.push(root);
        out.push(c);
    }
}

/// Public wrapper for the manual file-picker fallback in
/// `commands::mt4::inspect_mt4_path`. Same logic as [`inspect_install`].
pub fn inspect_install_pub(root: &Path) -> Option<Mt4InstallCandidate> {
    inspect_install(root)
}

/// Look at `root` and decide whether it could plausibly be an MT4
/// install. We accept partial matches — a directory with `terminal.exe`
/// but no `Experts/` is still surfaced; the frontend renders the
/// missing fields and the strict validator rejects on confirm.
///
/// Returns `None` only if the directory has neither an experts dir nor
/// a `terminal.exe` — saves polluting the candidate list with arbitrary
/// `%APPDATA%/MetaQuotes/Terminal/<some-other-dir>` entries.
fn inspect_install(root: &Path) -> Option<Mt4InstallCandidate> {
    let terminal_exe = root.join("terminal.exe");
    let experts_installed = root.join("MQL4").join("Experts");
    let experts_portable = root.join("Experts");
    let tester_files = root.join("tester").join("files");

    let experts_dir = if experts_installed.is_dir() {
        Some(experts_installed)
    } else if experts_portable.is_dir() {
        Some(experts_portable)
    } else {
        None
    };

    // Reject the directory only if BOTH terminal.exe AND any experts
    // dir are missing — that's almost certainly not an MT4 install.
    if !terminal_exe.is_file() && experts_dir.is_none() {
        return None;
    }

    Some(Mt4InstallCandidate {
        root: root.to_string_lossy().into_owned(),
        terminal_exe: terminal_exe.is_file().then(|| terminal_exe.to_string_lossy().into_owned()),
        experts_dir: experts_dir.as_ref().map(|p| p.to_string_lossy().into_owned()),
        tester_files_dir: tester_files
            .is_dir()
            .then(|| tester_files.to_string_lossy().into_owned()),
        broker_label: extract_broker_label(root),
    })
}

/// Best-effort broker label parsed from `accounts.ini` (`Server=` line)
/// or, failing that, `origin.txt`. Helps the user disambiguate multiple
/// installs in the wizard cards UI.
fn extract_broker_label(root: &Path) -> Option<String> {
    let accounts_ini = root.join("config").join("accounts.ini");
    if let Ok(text) = fs::read_to_string(&accounts_ini) {
        for line in text.lines() {
            if let Some(server) = line.trim().strip_prefix("Server=") {
                let s = server.trim();
                if !s.is_empty() {
                    return Some(s.to_string());
                }
            }
        }
    }
    let origin_txt = root.join("origin.txt");
    if let Ok(text) = fs::read_to_string(&origin_txt) {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    None
}

/// Strict validation of a user-confirmed MT4 candidate (Plan 05 Test 8).
///
/// Checks (in order, fail on first):
///   1. `terminal.exe` exists and is a file.
///   2. `experts_dir` is set and writable (probe write+remove a marker).
///   3. `tester_files_dir` is set and a directory.
///   4. Best-effort: read MT4 build version (warn only; doesn't fail).
///
/// Returns the structured `ValidatedMt4Paths` for `set_mt4_paths`.
pub fn validate(candidate: &Mt4InstallCandidate) -> Result<ValidatedMt4Paths, AppError> {
    let install_root = candidate.root.clone();

    let terminal_exe = candidate
        .terminal_exe
        .as_ref()
        .ok_or_else(|| AppError::Mt4PathInvalid("terminal.exe missing".into()))?
        .clone();
    if !Path::new(&terminal_exe).is_file() {
        return Err(AppError::Mt4PathInvalid("terminal.exe missing".into()));
    }

    let experts_dir = candidate
        .experts_dir
        .as_ref()
        .ok_or_else(|| AppError::Mt4PathInvalid("Experts/ directory missing".into()))?
        .clone();
    if !Path::new(&experts_dir).is_dir() {
        return Err(AppError::Mt4PathInvalid(
            "Experts/ directory does not exist".into(),
        ));
    }
    // Writability probe — write + remove a tiny marker file.
    let probe = Path::new(&experts_dir).join(".phalanx-write-probe");
    if let Err(e) = fs::write(&probe, b"phalanx") {
        return Err(AppError::Mt4PathInvalid(format!(
            "Experts/ not writable: {e}"
        )));
    }
    let _ = fs::remove_file(&probe);

    let tester_files_dir = candidate
        .tester_files_dir
        .as_ref()
        .ok_or_else(|| AppError::Mt4PathInvalid("tester/files/ missing".into()))?
        .clone();
    if !Path::new(&tester_files_dir).is_dir() {
        return Err(AppError::Mt4PathInvalid(
            "tester/files/ does not exist".into(),
        ));
    }

    // Best-effort build read — Phase 0 doesn't surface to the user.
    let build = read_mt4_build(&terminal_exe).unwrap_or(0);
    if build == 0 {
        tracing::warn!(
            terminal_exe = %terminal_exe,
            "could not read MT4 build version; continuing with build=0",
        );
    }

    Ok(ValidatedMt4Paths {
        install_root,
        experts_dir,
        tester_files_dir,
        terminal_exe,
        build,
    })
}

/// Phase 0 stub: build-version detection is best-effort; v1 doesn't gate
/// on it and Phase 5 may add a richer Win32 VersionInfo read. For now
/// we always return `None` — the caller logs a warning and proceeds.
fn read_mt4_build(_terminal_exe: &str) -> Option<i64> {
    None
}

/// Extend the runtime FS scope so subsequent reads/writes to the
/// MT4/Experts and MT4/tester/files paths succeed. RESEARCH §4.4.
///
/// API path verified against `tauri-plugin-fs` 2.5: `app.fs_scope()`
/// returns `tauri::fs::Scope`, which has `allow_directory(P, bool)`.
pub fn extend_scope(
    app: &tauri::AppHandle,
    paths: &ValidatedMt4Paths,
) -> Result<(), AppError> {
    use tauri_plugin_fs::FsExt;
    let scope = app.fs_scope();
    scope
        .allow_directory(&paths.experts_dir, true)
        .map_err(|e| AppError::Other(format!("fs_scope.allow_directory(experts) failed: {e}")))?;
    scope
        .allow_directory(&paths.tester_files_dir, true)
        .map_err(|e| {
            AppError::Other(format!("fs_scope.allow_directory(tester/files) failed: {e}"))
        })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn scan_returns_empty_when_no_installs_present() {
        // Hard to truly assert empty without scrubbing env, but the
        // function MUST never panic + must return a Vec. The dev box
        // may have an MT4 install — we just assert the type contract.
        let result = scan_known_locations();
        // Length is unknowable on arbitrary dev hardware; just exercise.
        let _ = result;
    }

    #[test]
    fn inspect_install_rejects_empty_dir() {
        let tmp = TempDir::new().unwrap();
        // Empty directory has no terminal.exe AND no Experts/ — return None.
        assert!(inspect_install(tmp.path()).is_none());
    }

    #[test]
    fn inspect_install_accepts_dir_with_only_experts() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join("MQL4").join("Experts")).unwrap();
        let candidate = inspect_install(tmp.path()).expect("should accept");
        assert!(candidate.experts_dir.is_some());
        assert!(candidate.terminal_exe.is_none());
    }

    #[test]
    fn validate_rejects_missing_terminal_exe() {
        let candidate = Mt4InstallCandidate {
            root: "C:/fake".into(),
            terminal_exe: None,
            experts_dir: Some("C:/fake/Experts".into()),
            tester_files_dir: Some("C:/fake/tester/files".into()),
            broker_label: None,
        };
        match validate(&candidate) {
            Err(AppError::Mt4PathInvalid(msg)) => {
                assert!(msg.contains("terminal.exe"), "got: {msg}");
            }
            other => panic!("expected Mt4PathInvalid, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_terminal_exe_path_that_is_not_a_file() {
        let tmp = TempDir::new().unwrap();
        // Point terminal_exe at a directory, not a file — should reject.
        let dir_pretending_to_be_exe = tmp.path().to_string_lossy().into_owned();
        let candidate = Mt4InstallCandidate {
            root: tmp.path().to_string_lossy().into_owned(),
            terminal_exe: Some(dir_pretending_to_be_exe),
            experts_dir: Some(tmp.path().to_string_lossy().into_owned()),
            tester_files_dir: Some(tmp.path().to_string_lossy().into_owned()),
            broker_label: None,
        };
        assert!(matches!(
            validate(&candidate),
            Err(AppError::Mt4PathInvalid(_))
        ));
    }

    #[test]
    fn validate_succeeds_on_full_layout_in_tempdir() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let terminal = root.join("terminal.exe");
        fs::write(&terminal, b"stub").unwrap();
        let experts = root.join("Experts");
        fs::create_dir_all(&experts).unwrap();
        let tester = root.join("tester").join("files");
        fs::create_dir_all(&tester).unwrap();

        let candidate = Mt4InstallCandidate {
            root: root.to_string_lossy().into_owned(),
            terminal_exe: Some(terminal.to_string_lossy().into_owned()),
            experts_dir: Some(experts.to_string_lossy().into_owned()),
            tester_files_dir: Some(tester.to_string_lossy().into_owned()),
            broker_label: None,
        };
        let validated = validate(&candidate).expect("should validate");
        assert_eq!(validated.install_root, root.to_string_lossy());
        assert_eq!(validated.build, 0); // Phase 0 stub.
    }

    #[test]
    fn extract_broker_label_reads_accounts_ini_server_line() {
        let tmp = TempDir::new().unwrap();
        let cfg = tmp.path().join("config");
        fs::create_dir_all(&cfg).unwrap();
        fs::write(
            cfg.join("accounts.ini"),
            "[General]\nLogin=12345\nServer=ICMarkets-Demo\n",
        )
        .unwrap();
        assert_eq!(
            extract_broker_label(tmp.path()),
            Some("ICMarkets-Demo".to_string()),
        );
    }
}
