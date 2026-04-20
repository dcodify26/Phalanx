//! Lint integration tests — the goal-backward proof that every rendered
//! donchian-breakout EA passes the phalanx-mql4-lint rules with zero findings.
//!
//! This test file is the build-time agreement between the generator and the linter:
//! if the template introduces a look-ahead bug, this test is the first line of
//! defense (CI is the second).
//!
//! Test file path: crates/phalanx-mql4-gen/tests/lint_integration.rs
//! Template root:  phalanx/templates/mql4/ (resolved relative to CARGO_MANIFEST_DIR)
//! Methodology:    phalanx/methodologies/donchian-breakout-baseline.v1.yaml

use phalanx_methodology::{MethodologyValidator, Methodology};
use phalanx_mql4_gen::{build_tera, compute_trader_spec_fingerprint, render, EaMetadata, RenderContext, TraderSpec};
use phalanx_mql4_lint::lint_template;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn templates_dir() -> PathBuf {
    // CARGO_MANIFEST_DIR = phalanx/src-tauri/crates/phalanx-mql4-gen
    // templates are at    phalanx/templates/mql4
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../templates/mql4")
}

fn methodologies_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../methodologies")
}

/// Load and validate a methodology YAML. Uses MethodologyValidator so the
/// test also verifies the YAML passes schema validation.
fn load_methodology(slug: &str) -> Methodology {
    let yaml_path = methodologies_dir().join(format!("{slug}.v1.yaml"));
    let yaml = std::fs::read_to_string(&yaml_path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {e}", yaml_path.display()));
    let validator = MethodologyValidator::from_embedded()
        .expect("MethodologyValidator must build from bundled schema");
    validator
        .validate(&yaml)
        .unwrap_or_else(|e| panic!("Methodology {slug} failed schema validation: {e:?}"))
}

fn make_donchian_ctx(methodology: Methodology, symbol: &str) -> RenderContext {
    let mut params = BTreeMap::new();
    params.insert("channel_period".to_string(), serde_json::json!(20));
    params.insert("atr_period".to_string(), serde_json::json!(14));
    params.insert("atr_mult".to_string(), serde_json::json!(2.0));
    params.insert("risk_pct".to_string(), serde_json::json!(1.0));
    params.insert("entry_shift".to_string(), serde_json::json!(1));

    let trader_spec = TraderSpec {
        trader_id: "00000000-0000-7000-8000-000000000001".to_string(),
        trader_name: "Alice".to_string(),
        param_values: params,
    };
    let fingerprint = compute_trader_spec_fingerprint(&trader_spec);
    let metadata = EaMetadata {
        methodology_id: methodology.id.clone(),
        methodology_version: methodology.schema_version,
        trader_spec_fingerprint: fingerprint,
        generator_version: "0.1.0".to_string(),
        scoring_formula_version: 1,
        disclaimer_version: 1,
        mt4_build_target: 1380,
        generated_at: "2026-04-20T12:00:00Z".to_string(),
        magic_number: 8_000_001,
    };
    let mut m = methodology;
    m.symbols = vec![symbol.to_string()];
    RenderContext {
        methodology: m,
        trader_spec,
        metadata,
    }
}

// ── Test 1: rendered donchian passes all lint rules (zero findings) ────────────

#[test]
fn donchian_rendered_passes_all_lint_rules() {
    let tera = build_tera(&templates_dir()).expect("build_tera must succeed");
    let methodology = load_methodology("donchian-breakout-baseline");
    let ctx = make_donchian_ctx(methodology, "XAUUSD");

    let rendered = render(&tera, &ctx).expect("render must succeed");

    let findings = lint_template(&rendered, Path::new("donchian-breakout-baseline.v1.tera"));

    if !findings.is_empty() {
        eprintln!("=== RENDERED OUTPUT ===");
        for (i, line) in rendered.lines().enumerate() {
            eprintln!("{:>4}: {line}", i + 1);
        }
        eprintln!("=== LINT FINDINGS ({}) ===", findings.len());
        for f in &findings {
            eprintln!("{f}");
        }
        panic!(
            "donchian-breakout-baseline rendered output has {} lint finding(s) — expected 0",
            findings.len()
        );
    }
}

// ── Test 2: rendered output contains risk block sentinels ─────────────────────

#[test]
fn donchian_rendered_contains_risk_block_sentinels() {
    let tera = build_tera(&templates_dir()).expect("build_tera must succeed");
    let methodology = load_methodology("donchian-breakout-baseline");
    let ctx = make_donchian_ctx(methodology, "XAUUSD");
    let rendered = render(&tera, &ctx).expect("render must succeed");

    let begin_pos = rendered
        .find("//#phalanx risk-block-begin")
        .expect("Rendered output must contain //#phalanx risk-block-begin");
    let end_pos = rendered
        .find("//#phalanx risk-block-end")
        .expect("Rendered output must contain //#phalanx risk-block-end");

    assert!(
        begin_pos < end_pos,
        "risk-block-begin must appear before risk-block-end"
    );
}

// ── Test 3: rendered output contains mandatory risk primitives ────────────────

#[test]
fn donchian_rendered_contains_mandatory_risk_primitives() {
    let tera = build_tera(&templates_dir()).expect("build_tera must succeed");
    let methodology = load_methodology("donchian-breakout-baseline");
    let ctx = make_donchian_ctx(methodology, "XAUUSD");
    let rendered = render(&tera, &ctx).expect("render must succeed");

    let required = [
        "iATR(",
        "MarketInfo(Symbol(), MODE_MINLOT",
        "MarketInfo(Symbol(), MODE_MAXLOT",
        "OrdersTotal() >=",
        "TimeDayOfWeek",
        "Broker_GMT_Offset",
        "NewsBlackoutStart",
        "MaxDailyDrawdown",
    ];
    for token in required {
        assert!(
            rendered.contains(token),
            "Rendered output must contain `{token}`"
        );
    }
}

// ── Test 4: OrderSend stoploss argument is not a zero literal ─────────────────

#[test]
fn donchian_ordersend_has_non_zero_sl_arg() {
    let tera = build_tera(&templates_dir()).expect("build_tera must succeed");
    let methodology = load_methodology("donchian-breakout-baseline");
    let ctx = make_donchian_ctx(methodology, "XAUUSD");
    let rendered = render(&tera, &ctx).expect("render must succeed");

    // The ordersend_sl lint rule already catches this; this test provides
    // an explicit human-readable assertion.
    // Find all OrderSend calls and check arg[5] is not "0" or "0.0"
    let zero_sl_pattern = regex::Regex::new(r"OrderSend\s*\(").unwrap();
    for m in zero_sl_pattern.find_iter(&rendered) {
        let after = &rendered[m.start()..];
        // Extract to closing paren
        let mut depth = 0i32;
        let mut args = Vec::new();
        let mut arg_start = 0usize;
        let call_start = after.find('(').unwrap();
        let inner = &after[call_start + 1..];
        for (i, ch) in inner.char_indices() {
            match ch {
                '(' | '[' => depth += 1,
                ')' | ']' => {
                    if depth == 0 {
                        args.push(inner[arg_start..i].trim().to_string());
                        break;
                    }
                    depth -= 1;
                }
                ',' if depth == 0 => {
                    args.push(inner[arg_start..i].trim().to_string());
                    arg_start = i + 1;
                }
                _ => {}
            }
        }
        if let Some(sl_arg) = args.get(5) {
            assert!(
                sl_arg != "0" && sl_arg != "0.0",
                "OrderSend stoploss arg (index 5) must not be zero literal, got: `{sl_arg}`"
            );
        }
    }
}

// ── Test 5: entry signal uses shift=1 for iHighest, iLowest, iATR ────────────

#[test]
fn donchian_entry_uses_shift_literal_one() {
    let tera = build_tera(&templates_dir()).expect("build_tera must succeed");
    let methodology = load_methodology("donchian-breakout-baseline");
    let ctx = make_donchian_ctx(methodology, "XAUUSD");
    let rendered = render(&tera, &ctx).expect("render must succeed");

    // All three core indicator calls must use shift=1 (last arg ", 1)")
    for indicator in ["iHighest(", "iLowest(", "iATR("] {
        assert!(
            rendered.contains(indicator),
            "Rendered output must contain `{indicator}`"
        );
    }

    // Verify no iATR/iHighest/iLowest calls use shift=0
    let zero_shift = regex::Regex::new(
        r"i(?:Highest|Lowest|ATR)\s*\([^)]*,\s*0\s*\)"
    )
    .unwrap();
    assert!(
        !zero_shift.is_match(&rendered),
        "No iHighest/iLowest/iATR call may use shift=0"
    );
}

// ── Test 6: methodology YAML declares entry_shift as shift_literal ────────────

#[test]
fn donchian_methodology_yaml_declares_shift_literal_param() {
    use phalanx_methodology::model::ParameterKind;

    let methodology = load_methodology("donchian-breakout-baseline");
    let entry_shift = methodology
        .parameters
        .iter()
        .find(|p| p.name == "entry_shift")
        .expect("methodology must have an 'entry_shift' parameter");

    assert_eq!(
        entry_shift.kind,
        ParameterKind::ShiftLiteral,
        "entry_shift must have kind=shift_literal"
    );
    assert_eq!(
        entry_shift.min,
        Some(1.0),
        "entry_shift min must be 1 (schema prevents look-ahead)"
    );
}
