//! Hardened pre-scan of the user's MT4/Experts/ folder for external magic numbers.
//!
//! Security-Engineer mandated guards (CONTEXT.md §"Pre-scan MT4/Experts/"):
//! - Byte limit per file: 2 MiB — skip + `tracing::warn!` if larger.
//! - Wall-clock timeout per file: 500 ms — skip + `tracing::warn!` on timeout.
//! - Symlink refusal — skip + `tracing::warn!` on symlink detection.
//! - Malformed UTF-8 — skip + `tracing::warn!`, NEVER panic.
//! - Regex-only parse — never executes or `#include`s the file.
//!
//! Re-run is idempotent: `reserve_external` uses INSERT OR IGNORE so
//! calling this function multiple times is safe.

use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use phalanx_repository::MagicAllocator;
use regex::Regex;

/// Maximum byte size of a single `.mq4` file we will read.
/// Files larger than this are skipped + logged. Per CONTEXT.md 2 MiB limit.
pub const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024; // 2 MiB

/// Per-file wall-clock read timeout in milliseconds.
/// Files that take longer than this to read are skipped + logged.
/// Per CONTEXT.md 500 ms limit.
pub const PER_FILE_TIMEOUT_MS: u64 = 500;

static MAGIC_REGEX: OnceLock<Regex> = OnceLock::new();

/// Returns the compiled (singleton) magic-literal regex.
///
/// Pattern: case-insensitive `\bmagic\w*\s*=\s*(\d+)`
/// Matches:
///   - `magic = 8000042`
///   - `Magic_Number = 8000042`
///   - `MAGIC=8000042`
///   - `input int Magic_Number = 8000042;`
fn magic_regex() -> &'static Regex {
    MAGIC_REGEX.get_or_init(|| {
        // Case-insensitive; word-boundary on 'magic' prevents partial matches
        // like `PerformanceMagic = 5`. Capture group 1 = the numeric literal.
        Regex::new(r"(?i)\bmagic\w*\s*=\s*(\d+)").expect("valid magic-literal regex")
    })
}

/// Outcome summary from one pre-scan run.
///
/// Derives `Serialize` + `specta::Type` so it can be returned from the
/// `run_magic_pre_scan` Tauri command via the IPC boundary.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize, specta::Type)]
pub struct PreScanReport {
    /// Number of `.mq4` files successfully read + parsed.
    pub files_scanned: usize,
    /// Number of files skipped because they exceeded `MAX_FILE_BYTES`.
    pub files_skipped_too_large: usize,
    /// Number of files skipped due to malformed UTF-8 or read error.
    pub files_skipped_malformed: usize,
    /// Number of files skipped because they exceeded `PER_FILE_TIMEOUT_MS`.
    pub files_skipped_timeout: usize,
    /// All numeric magic literals found across all parsed files (before
    /// namespace filtering).
    pub magics_found: Vec<i64>,
    /// Number of rows actually inserted into `magic_numbers` (after
    /// namespace + duplicate filtering by `reserve_external`).
    pub magics_reserved: usize,
}

/// Recursively scan `experts_dir` for `.mq4` files, extract every
/// `magic = <N>` assignment, and reserve them in the `magic_numbers` table
/// via `allocator.reserve_external()`.
///
/// # Errors
///
/// Returns `Err(std::io::Error)` only on fatal errors reading the root
/// directory. File-level failures (symlinks, oversized, malformed,
/// timeout) are logged and counted in the report — they do NOT propagate.
///
/// # Panics
///
/// Never. All error paths within the per-file loop are handled with
/// `tracing::warn!` + `continue`.
pub async fn pre_scan_external_magics(
    experts_dir: &Path,
    allocator: &MagicAllocator,
) -> Result<PreScanReport, std::io::Error> {
    let mut report = PreScanReport::default();

    // Iterative DFS over directories (avoids deep recursion on large trees).
    let mut queue: Vec<std::path::PathBuf> = vec![experts_dir.to_path_buf()];

    while let Some(dir) = queue.pop() {
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(e) => e,
            Err(e) => {
                tracing::warn!(?dir, %e, "pre-scan: read_dir failed, skipping directory");
                continue;
            }
        };

        loop {
            let entry = match entries.next_entry().await {
                Ok(Some(e)) => e,
                Ok(None) => break,
                Err(e) => {
                    tracing::warn!(?dir, %e, "pre-scan: next_entry error, skipping remainder");
                    break;
                }
            };

            let path = entry.path();

            // ── Metadata + symlink guard ──────────────────────────────────
            let md = match entry.metadata().await {
                Ok(m) => m,
                Err(e) => {
                    tracing::warn!(?path, %e, "pre-scan: metadata failed, skipping");
                    continue;
                }
            };

            // Security-Engineer mandate: refuse to follow symlinks.
            // `metadata()` on a DirEntry follows symlinks (returns target's
            // metadata). We need `symlink_metadata()` for accurate detection.
            match tokio::fs::symlink_metadata(&path).await {
                Ok(sym_md) if sym_md.is_symlink() => {
                    tracing::warn!(?path, "pre-scan: skipping symlink");
                    continue;
                }
                Err(e) => {
                    tracing::warn!(?path, %e, "pre-scan: symlink_metadata failed, skipping");
                    continue;
                }
                Ok(_) => {} // Not a symlink — proceed.
            }

            if md.is_dir() {
                queue.push(path);
                continue;
            }

            // ── Extension filter ──────────────────────────────────────────
            if path.extension().and_then(|s| s.to_str()) != Some("mq4") {
                continue;
            }

            // ── Byte-limit guard ──────────────────────────────────────────
            if md.len() > MAX_FILE_BYTES {
                tracing::warn!(
                    ?path,
                    size_bytes = md.len(),
                    limit_bytes = MAX_FILE_BYTES,
                    "pre-scan: file exceeds 2 MiB limit, skipping"
                );
                report.files_skipped_too_large += 1;
                continue;
            }

            // ── Wall-clock-bounded read ───────────────────────────────────
            let read_result = tokio::time::timeout(
                Duration::from_millis(PER_FILE_TIMEOUT_MS),
                tokio::fs::read(&path),
            )
            .await;

            let bytes = match read_result {
                Ok(Ok(b)) => b,
                Ok(Err(e)) => {
                    tracing::warn!(?path, %e, "pre-scan: file read error, skipping");
                    report.files_skipped_malformed += 1;
                    continue;
                }
                Err(_timeout) => {
                    tracing::warn!(
                        ?path,
                        timeout_ms = PER_FILE_TIMEOUT_MS,
                        "pre-scan: file read timed out, skipping"
                    );
                    report.files_skipped_timeout += 1;
                    continue;
                }
            };

            // ── UTF-8 guard ───────────────────────────────────────────────
            let text = match std::str::from_utf8(&bytes) {
                Ok(t) => t,
                Err(_) => {
                    tracing::warn!(?path, "pre-scan: malformed UTF-8, skipping");
                    report.files_skipped_malformed += 1;
                    continue;
                }
            };

            // ── Regex extraction ──────────────────────────────────────────
            report.files_scanned += 1;

            for cap in magic_regex().captures_iter(text) {
                if let Some(Ok(n)) = cap.get(1).map(|m| m.as_str().parse::<i64>()) {
                    report.magics_found.push(n);
                }
            }
        }
    }

    // ── Reserve all found magics ──────────────────────────────────────────────
    // Out-of-namespace values are silently dropped by reserve_external.
    report.magics_reserved = allocator
        .reserve_external(&report.magics_found)
        .await
        .map_err(|e| std::io::Error::other(e.to_string()))?;

    tracing::info!(
        scanned = report.files_scanned,
        found = report.magics_found.len(),
        reserved = report.magics_reserved,
        skipped_too_large = report.files_skipped_too_large,
        skipped_malformed = report.files_skipped_malformed,
        skipped_timeout = report.files_skipped_timeout,
        "pre-scan of MT4/Experts/ complete"
    );

    Ok(report)
}
