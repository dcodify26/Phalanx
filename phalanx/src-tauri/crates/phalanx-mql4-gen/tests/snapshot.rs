//! Parameterised (methodology, symbol) snapshot harness.
//!
//! Phase 3 populates donchian × {XAUUSD, GBPJPY}; Phase 3.1 appends 7 more slugs.
//! The harness is DESIGNED for 8×N from day one (CONTEXT.md §Expert Review).
//!
//! ## Snapshot determinism
//!
//! All fields that would churn across runs (generator_version, generated_at,
//! magic_number, trader_id) are LOCKED to constant fixture values. If the
//! rendered output changes for a locked fixture, the snapshot diff shows exactly
//! what changed and why. Running `cargo insta test --accept -p phalanx-mql4-gen`
//! updates the committed snapshots.
//!
//! ## Phase 3.1 TODO — append these slugs × their YAML symbols to FIXTURES:
//!
//! | Methodology slug              | Typical symbols                |
//! |-------------------------------|--------------------------------|
//! | smc-order-blocks              | XAUUSD, EURUSD                 |
//! | ict-silver-bullet             | XAUUSD, EURUSD                 |
//! | malaysian-snr-mtf-tl          | XAUUSD, GBPJPY, EURUSD         |
//! | wyckoff-spring-upthrust       | XAUUSD, EURUSD                 |
//! | bollinger-mean-reversion      | EURUSD, GBPJPY                 |
//! | ema-ribbon-trend              | EURUSD, GBPJPY                 |
//! | harmonic-bat-pattern          | XAUUSD, EURUSD                 |
//!
//! Phase 3.1 backfill: add the above as additional entries in FIXTURES,
//! run `cargo insta test --accept -p phalanx-mql4-gen`, commit snapshots.
//! No harness rewrite required — just extend the slice.

use insta::assert_snapshot;
use phalanx_methodology::{Methodology, MethodologyValidator};
use phalanx_mql4_gen::{build_tera, compute_trader_spec_fingerprint, render, EaMetadata, RenderContext, TraderSpec};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Phase 3 fixtures: donchian × {XAUUSD, GBPJPY}.
/// Phase 3.1 will extend this slice with the 7 remaining methodology slugs.
const FIXTURES: &[(&str, &str)] = &[
    ("donchian-breakout-baseline", "XAUUSD"),
    ("donchian-breakout-baseline", "GBPJPY"),
    // Phase 3.1 will append:
    // ("smc-order-blocks", "XAUUSD"),
    // ("ict-silver-bullet", "XAUUSD"),
    // ("malaysian-snr-mtf-tl", "XAUUSD"),
    // ("wyckoff-spring-upthrust", "XAUUSD"),
    // ("bollinger-mean-reversion", "EURUSD"),
    // ("ema-ribbon-trend", "EURUSD"),
    // ("harmonic-bat-pattern", "XAUUSD"),
];

fn templates_dir() -> PathBuf {
    // CARGO_MANIFEST_DIR = phalanx/src-tauri/crates/phalanx-mql4-gen
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../templates/mql4")
}

fn methodologies_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../methodologies")
}

fn render_for(slug: &str, symbol: &str) -> String {
    let tera = build_tera(&templates_dir()).expect("build_tera must succeed");

    let yaml_path = methodologies_dir().join(format!("{slug}.v1.yaml"));
    let yaml = std::fs::read_to_string(&yaml_path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {e}", yaml_path.display()));

    let validator = MethodologyValidator::from_embedded()
        .expect("MethodologyValidator must build");
    let methodology: Methodology = validator
        .validate(&yaml)
        .unwrap_or_else(|e| panic!("Methodology {slug} failed validation: {e:?}"));

    // All fixture values are LOCKED for snapshot determinism.
    let mut params = BTreeMap::new();
    params.insert("channel_period".to_string(), serde_json::json!(20));
    params.insert("atr_period".to_string(), serde_json::json!(14));
    params.insert("atr_mult".to_string(), serde_json::json!(2.0));
    params.insert("risk_pct".to_string(), serde_json::json!(1.0));
    params.insert("entry_shift".to_string(), serde_json::json!(1));

    let trader_spec = TraderSpec {
        trader_id: "00000000-0000-7000-8000-000000000001".to_string(), // LOCKED
        trader_name: "Alice".to_string(),
        param_values: params,
    };

    let metadata = EaMetadata {
        methodology_id: methodology.id.clone(),
        methodology_version: methodology.schema_version,
        trader_spec_fingerprint: compute_trader_spec_fingerprint(&trader_spec),
        generator_version: "0.1.0".to_string(),       // LOCKED — not env!("CARGO_PKG_VERSION")
        scoring_formula_version: 1,
        disclaimer_version: 1,
        mt4_build_target: 1380,
        generated_at: "2026-04-20T12:00:00Z".to_string(), // LOCKED — not SystemTime::now()
        magic_number: 8_000_001,                           // LOCKED
    };

    // Override methodology.symbols for this snapshot to exactly [symbol]
    let mut m = methodology;
    m.symbols = vec![symbol.to_string()];

    let ctx = RenderContext {
        methodology: m,
        trader_spec,
        metadata,
    };
    render(&tera, &ctx).expect("render must succeed")
}

/// Iterate over all (slug, symbol) fixture pairs and assert snapshot stability.
///
/// On first run: `cargo insta test --accept -p phalanx-mql4-gen` to accept.
/// On subsequent runs: `cargo insta test --check -p phalanx-mql4-gen` to verify.
#[test]
fn all_fixtures_render_stable() {
    for (slug, symbol) in FIXTURES {
        let rendered = render_for(slug, symbol);
        // Snapshot name: donchian_breakout_baseline_XAUUSD (hyphens → underscores)
        let name = format!("{}_{}", slug.replace('-', "_"), symbol);
        assert_snapshot!(name, rendered);
    }
}
