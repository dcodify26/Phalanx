//! Metadata header emission + synthetic-curve disclaimer.
//!
//! The disclaimer wording is locked by Compliance (CONTEXT.md §Generated EA
//! file contract). Changing it requires a code change + `DISCLAIMER_VERSION`
//! bump — intentional friction so accidental wording changes are caught at
//! code review.
//!
//! The header is PREPENDED in Rust (outside the Tera render) so template
//! authors cannot accidentally omit the disclaimer or mis-format a key.
//! This is the Compliance audit-load-bearing invariant for Plan 03-02.

use sha2::{Digest, Sha256};

use crate::context::{EaMetadata, TraderSpec};

// ─── Locked wording ───────────────────────────────────────────────────────────
/// Synthetic-curve disclaimer. Wording locked by Compliance (CONTEXT.md).
/// Changing this string REQUIRES a `DISCLAIMER_VERSION` bump.
pub const SYNTHETIC_CURVE_DISCLAIMER: &str = "SYNTHETIC CURVE — This EA was generated from a methodology template. Backtest and forward-test results on real broker data will differ from any synthetic curves shown at generation time. Past performance is not indicative of future results.";

/// Current disclaimer version. Mirror of the value in `phalanx-app`
/// (`DISCLAIMER_VERSION = 1` from Plan 00-04). Emitted into every EA header
/// as an audit trail for disclaimer text changes.
pub const DISCLAIMER_VERSION: i32 = 1;

// ─── Header emission ─────────────────────────────────────────────────────────

/// Emit the MQL4 metadata comment block for an EA.
///
/// Output format:
/// ```text
/// // SYNTHETIC CURVE — <disclaimer>
/// //#phalanx methodology_id: <value>
/// //#phalanx methodology_version: <value>
/// ... (9 //#phalanx lines total)
/// ```
///
/// Lines appear in the locked order specified in CONTEXT.md:
/// methodology_id, methodology_version, trader_spec_fingerprint,
/// generator_version, scoring_formula_version, disclaimer_version,
/// mt4_build_target, generated_at, magic_number.
pub fn emit_header(metadata: &EaMetadata) -> String {
    let mut lines = Vec::with_capacity(12);

    // Disclaimer comment (verbatim locked wording, prefixed as MQL4 comment)
    lines.push(format!("// {SYNTHETIC_CURVE_DISCLAIMER}"));

    // 9 //#phalanx key: value lines in locked order
    lines.push(format!(
        "//#phalanx methodology_id: {}",
        metadata.methodology_id
    ));
    lines.push(format!(
        "//#phalanx methodology_version: {}",
        metadata.methodology_version
    ));
    lines.push(format!(
        "//#phalanx trader_spec_fingerprint: {}",
        metadata.trader_spec_fingerprint
    ));
    lines.push(format!(
        "//#phalanx generator_version: {}",
        metadata.generator_version
    ));
    lines.push(format!(
        "//#phalanx scoring_formula_version: {}",
        metadata.scoring_formula_version
    ));
    lines.push(format!(
        "//#phalanx disclaimer_version: {}",
        metadata.disclaimer_version
    ));
    lines.push(format!(
        "//#phalanx mt4_build_target: {}",
        metadata.mt4_build_target
    ));
    lines.push(format!(
        "//#phalanx generated_at: {}",
        metadata.generated_at
    ));
    lines.push(format!(
        "//#phalanx magic_number: {}",
        metadata.magic_number
    ));

    lines.join("\n")
}

// ─── Fingerprint ─────────────────────────────────────────────────────────────

/// Compute a deterministic SHA-256 fingerprint for a `TraderSpec`.
///
/// The fingerprint is the lowercase hex digest of the SHA-256 of the
/// canonicalised JSON of `spec`. `TraderSpec.param_values` is a `BTreeMap`
/// so key ordering is deterministic; `serde_json::to_string` produces a
/// stable, compact JSON representation.
///
/// Two calls with identical `spec` values always return the same 64-char hex.
/// Two calls with different `param_values` (or trader_id / trader_name) always
/// return different values.
pub fn compute_trader_spec_fingerprint(spec: &TraderSpec) -> String {
    let canonical_json =
        serde_json::to_string(spec).expect("TraderSpec is always JSON-serialisable");
    let digest = Sha256::digest(canonical_json.as_bytes());
    format!("{digest:x}")
}
