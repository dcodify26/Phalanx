//! MQL4 Expert Advisor template renderer (Tera-based).
//!
//! Pure crate — no I/O, no DB, no Tauri. The host layer (`services::generate`)
//! owns all I/O, magic-number allocation, and atomic file writes.
//!
//! ## Usage
//!
//! ```rust,ignore
//! use phalanx_mql4_gen::{build_tera, render, RenderContext};
//!
//! let tera = build_tera(Path::new("phalanx/templates/mql4")).unwrap();
//! let mql4_src = render(&tera, &ctx).unwrap();
//! ```
//!
//! ## Autoescape
//!
//! Tera's autoescape is **explicitly disabled** (`tera.autoescape_on(vec![])`)
//! because MQL4 source code contains `{` and `}` characters that Tera's HTML
//! escaper would mangle. This is load-bearing — do NOT remove it.
//! Reference: RESEARCH.md §Pattern 2.
//!
//! ## Metadata header
//!
//! The `//#phalanx` metadata block and the synthetic-curve disclaimer are
//! PREPENDED in Rust (outside the Tera render) via `emit_header()`. Template
//! authors cannot accidentally omit them — the header is invisible to the
//! Tera template. This is the Compliance audit-load-bearing invariant.

#![forbid(unsafe_code)]

pub mod context;
pub mod error;
pub mod metadata;

pub use context::{EaMetadata, RenderContext, TraderSpec};
pub use error::GeneratorError;
pub use metadata::{
    compute_trader_spec_fingerprint, emit_header, DISCLAIMER_VERSION, SYNTHETIC_CURVE_DISCLAIMER,
};

use std::path::Path;
use tera::Tera;

/// Build a Tera instance that loads all `*.tera` files under `template_dir`.
///
/// Call ONCE per process (or once per test). The returned `Tera` instance is
/// cheaply cloneable and should be shared via `Arc<Tera>` in the host layer.
///
/// **Autoescape is explicitly disabled** — see crate-level doc.
pub fn build_tera(template_dir: &Path) -> Result<Tera, GeneratorError> {
    // Normalise Windows backslashes for Tera's glob parser
    let dir = template_dir
        .display()
        .to_string()
        .replace('\\', "/");
    let pattern = format!("{dir}/**/*.tera");
    let mut tera = Tera::new(&pattern)?;
    // CRITICAL: disable autoescape so MQL4 { } are never HTML-escaped.
    tera.autoescape_on(vec![]);
    Ok(tera)
}

/// Render a methodology template into an MQL4 source string.
///
/// **Pure** — no I/O, no DB, no Tauri. Returns the full `.mq4` content
/// including the prepended metadata header.
///
/// The `tera` instance must have been built via `build_tera()` (autoescape OFF).
pub fn render(tera: &Tera, ctx: &RenderContext) -> Result<String, GeneratorError> {
    let template_name = &ctx.methodology.template;

    // Check the template exists before attempting to render
    if tera
        .get_template_names()
        .find(|n| *n == template_name.as_str())
        .is_none()
    {
        return Err(GeneratorError::TemplateNotFound {
            template: template_name.clone(),
        });
    }

    let tera_ctx = tera::Context::from_serialize(ctx)?;
    let rendered = tera.render(template_name, &tera_ctx)?;

    // Prepend the metadata header. Template authors never see this; it is
    // impossible for a template to omit the synthetic-curve disclaimer.
    let header = emit_header(&ctx.metadata);
    Ok(format!("{header}\n\n{rendered}"))
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use phalanx_methodology::{
        model::{Family, Parameter, ParameterKind, Timeframe},
        JsonValue, Methodology,
    };
    use std::collections::BTreeMap;

    // ── Fixture helpers ───────────────────────────────────────────────────────

    fn minimal_methodology(template: &str) -> Methodology {
        Methodology {
            schema_version: 1,
            id: "donchian-breakout-baseline".to_string(),
            name: "Donchian Breakout (Baseline)".to_string(),
            family: Family::Donchian,
            description: "Test fixture methodology".to_string(),
            symbols: vec!["XAUUSD".to_string()],
            timeframes: vec![Timeframe::H1],
            parameters: vec![Parameter {
                name: "channel_period".to_string(),
                kind: ParameterKind::Int,
                default: JsonValue(serde_json::json!(20)),
                min: Some(5.0),
                max: Some(200.0),
                values: None,
                description: Some("Lookback period".to_string()),
            }],
            template: template.to_string(),
            citations: vec![],
            risk_hints: None,
        }
    }

    fn minimal_trader_spec() -> TraderSpec {
        let mut params = BTreeMap::new();
        params.insert("channel_period".to_string(), serde_json::json!(20));
        TraderSpec {
            trader_id: "00000000-0000-7000-8000-000000000001".to_string(),
            trader_name: "Alice".to_string(),
            param_values: params,
        }
    }

    fn minimal_metadata(methodology: &Methodology, trader_spec: &TraderSpec) -> EaMetadata {
        EaMetadata {
            methodology_id: methodology.id.clone(),
            methodology_version: methodology.schema_version,
            trader_spec_fingerprint: compute_trader_spec_fingerprint(trader_spec),
            generator_version: "0.1.0".to_string(),
            scoring_formula_version: 1,
            disclaimer_version: 1,
            mt4_build_target: 1380,
            generated_at: "2026-04-20T12:00:00Z".to_string(),
            magic_number: 8_000_001,
        }
    }

    fn build_inline_tera(template_name: &str, body: &str) -> Tera {
        let mut tera = Tera::default();
        tera.add_raw_template(template_name, body)
            .expect("inline template must parse");
        // CRITICAL: autoescape OFF — same as build_tera()
        tera.autoescape_on(vec![]);
        tera
    }

    fn minimal_ctx(template: &str) -> (RenderContext, Tera) {
        let m = minimal_methodology(template);
        let ts = minimal_trader_spec();
        let meta = minimal_metadata(&m, &ts);
        let tera = build_inline_tera(template, "// body {{ methodology.id }}");
        let ctx = RenderContext {
            methodology: m,
            trader_spec: ts,
            metadata: meta,
        };
        (ctx, tera)
    }

    // ── Test 1: render() returns Ok + first //#phalanx line is methodology_id ─

    #[test]
    fn render_returns_ok_and_starts_with_methodology_id_header() {
        let (ctx, tera) = minimal_ctx("fixture.v1.tera");
        let result = render(&tera, &ctx).expect("render should succeed");
        // The header begins with the disclaimer comment, followed immediately
        // by the first //#phalanx line which must be methodology_id.
        let first_phalanx_line = result
            .lines()
            .find(|l| l.starts_with("//#phalanx"))
            .expect("at least one //#phalanx line must exist");
        assert_eq!(
            first_phalanx_line,
            "//#phalanx methodology_id: donchian-breakout-baseline",
            "First //#phalanx line must be methodology_id. Got:\n{result}"
        );
    }

    // ── Test 2: all 9 //#phalanx key: value lines present ────────────────────

    #[test]
    fn render_contains_all_9_phalanx_header_lines() {
        let (ctx, tera) = minimal_ctx("fixture.v1.tera");
        let result = render(&tera, &ctx).expect("render should succeed");

        let expected_keys = [
            "//#phalanx methodology_id:",
            "//#phalanx methodology_version:",
            "//#phalanx trader_spec_fingerprint:",
            "//#phalanx generator_version:",
            "//#phalanx scoring_formula_version:",
            "//#phalanx disclaimer_version:",
            "//#phalanx mt4_build_target:",
            "//#phalanx generated_at:",
            "//#phalanx magic_number:",
        ];
        for key in expected_keys {
            assert!(
                result.contains(key),
                "Header must contain `{key}`. Got:\n{result}"
            );
        }
    }

    // ── Test 3: synthetic-curve disclaimer is present with locked wording ─────

    #[test]
    fn render_contains_synthetic_curve_disclaimer() {
        let (ctx, tera) = minimal_ctx("fixture.v1.tera");
        let result = render(&tera, &ctx).expect("render should succeed");

        // The disclaimer line must start with "// SYNTHETIC CURVE —"
        assert!(
            result.contains("// SYNTHETIC CURVE —"),
            "Disclaimer comment prefix must be present. Got:\n{result}"
        );
        // Full locked wording must also appear
        assert!(
            result.contains(SYNTHETIC_CURVE_DISCLAIMER),
            "Full locked disclaimer text must appear in output"
        );
    }

    // ── Test 4: trader_spec_fingerprint is deterministic ─────────────────────

    #[test]
    fn trader_spec_fingerprint_is_deterministic() {
        let ts = minimal_trader_spec();
        let fp1 = compute_trader_spec_fingerprint(&ts);
        let fp2 = compute_trader_spec_fingerprint(&ts);

        assert_eq!(fp1, fp2, "Same TraderSpec must produce the same fingerprint");
        assert_eq!(fp1.len(), 64, "SHA-256 hex digest must be 64 chars");
        assert!(
            fp1.chars().all(|c| c.is_ascii_hexdigit()),
            "Fingerprint must be lowercase hex"
        );

        // Different param_values → different fingerprint
        let mut ts2 = ts.clone();
        ts2.param_values
            .insert("channel_period".to_string(), serde_json::json!(99));
        let fp3 = compute_trader_spec_fingerprint(&ts2);
        assert_ne!(fp1, fp3, "Different param_values must produce different fingerprint");
    }

    // ── Test 5: TemplateLoad error surfaces on broken template ────────────────

    #[test]
    fn template_load_error_on_broken_template() {
        // A syntactically broken Tera template — unclosed block tag.
        // Tera::new("nonexistent/*.tera") returns Ok (empty Tera) when no
        // files match, so we use add_raw_template to force a parse error.
        let broken = "{% if %}";
        let mut tera = Tera::default();
        let result = tera.add_raw_template("broken.v1.tera", broken);
        assert!(
            result.is_err(),
            "Broken template should fail to parse: {:?}",
            result
        );
        // Confirm it maps to GeneratorError::TemplateLoad
        let gen_err: GeneratorError = result.unwrap_err().into();
        match gen_err {
            GeneratorError::TemplateLoad(_) => {} // expected
            other => panic!("Expected TemplateLoad, got: {other:?}"),
        }
    }

    // ── Test 6: TemplateNotFound when template field points to missing file ───

    #[test]
    fn render_returns_template_not_found_for_missing_template() {
        let mut m = minimal_methodology("foo.tera");
        m.template = "foo.tera".to_string();
        let ts = minimal_trader_spec();
        let meta = minimal_metadata(&m, &ts);
        let ctx = RenderContext {
            methodology: m,
            trader_spec: ts,
            metadata: meta,
        };

        // Tera instance with a DIFFERENT template (not foo.tera)
        let tera = build_inline_tera("other.v1.tera", "// body");

        match render(&tera, &ctx) {
            Err(GeneratorError::TemplateNotFound { template }) => {
                assert_eq!(template, "foo.tera");
            }
            other => panic!("Expected TemplateNotFound, got: {other:?}"),
        }
    }
}
