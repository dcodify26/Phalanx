//! Broker-fixture snapshot harness — Phase 1 exit gate.
//!
//! One `#[test]` per fixture file. Failure of any one test points at
//! exactly which broker broke (the reason for not collapsing them into
//! one parameterised macro). Snapshots live next door at
//! `tests/snapshots/`. To accept new snapshots after a deliberate
//! parser change, run `cargo insta test --accept` in this crate dir
//! and commit the resulting `.snap` files alongside the parser change.

use phalanx_mt4_parser::{parse_report, ParsedReport};
use std::path::PathBuf;

fn fixture_bytes(name: &str) -> Vec<u8> {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("tests");
    p.push("fixtures");
    p.push(name);
    std::fs::read(&p).unwrap_or_else(|e| panic!("failed to read {p:?}: {e}"))
}

#[test]
fn icmarkets_xauusd_2024_12() {
    let bytes = fixture_bytes("icmarkets-xauusd-2024-12.htm");
    let parsed = parse_report(&bytes).expect("parse");
    if let ParsedReport::Single(s) = &parsed {
        assert_eq!(s.locale, phalanx_mt4_parser::Locale::Dot);
        assert!(s.broker.raw.contains("IC Markets-Demo"));
        assert_eq!(s.header.symbol, "XAUUSD");
        assert!((s.header.modelling_quality_pct - 99.90).abs() < 1e-6);
        assert_eq!(s.header.total_trades, 200);
        let round_trips = s
            .trades
            .iter()
            .filter(|t| matches!(t, phalanx_mt4_parser::Trade::RoundTrip { .. }))
            .count();
        assert_eq!(round_trips, 200);
    } else {
        panic!("expected Single, got {parsed:?}");
    }
    insta::assert_json_snapshot!(parsed, {
        ".Single.trades" => "<200 trades>",
        ".Single.equity" => "<401 equity points>",
    });
}

#[test]
fn pepperstone_eurusd_2023_h2_decimal_comma() {
    let bytes = fixture_bytes("pepperstone-eurusd-2023-h2.htm");
    let parsed = parse_report(&bytes).expect("parse");
    if let ParsedReport::Single(s) = &parsed {
        assert_eq!(s.locale, phalanx_mt4_parser::Locale::Comma);
        assert!(s.broker.raw.contains("Pepperstone"));
        assert_eq!(s.header.symbol, "EURUSD");
        assert_eq!(s.header.total_trades, 60);
    } else {
        panic!("expected Single, got {parsed:?}");
    }
    insta::assert_json_snapshot!(parsed, {
        ".Single.trades" => "<60 trades>",
        ".Single.equity" => "<121 equity points>",
    });
}

#[test]
fn xm_gbpjpy_2024_q4() {
    let bytes = fixture_bytes("xm-gbpjpy-2024-q4.htm");
    let parsed = parse_report(&bytes).expect("parse");
    if let ParsedReport::Single(s) = &parsed {
        // XM fixture uses comma format — assert the detector picked it up.
        assert_eq!(s.locale, phalanx_mt4_parser::Locale::Comma);
        assert!(s.broker.raw.contains("XMGlobal"));
        assert_eq!(s.header.symbol, "GBPJPY");
        assert_eq!(s.header.total_trades, 80);
    } else {
        panic!("expected Single, got {parsed:?}");
    }
    insta::assert_json_snapshot!(parsed, {
        ".Single.trades" => "<80 trades>",
        ".Single.equity" => "<161 equity points>",
    });
}

#[test]
fn exness_xauusd_2024_h1_cyrillic_headers() {
    let bytes = fixture_bytes("exness-xauusd-2024-h1.htm");
    let parsed = parse_report(&bytes).expect("parse");
    if let ParsedReport::Single(s) = &parsed {
        // The Cyrillic-headers gate. Encoding should be windows-1251.
        assert_eq!(s.encoding, "windows-1251");
        assert_eq!(s.locale, phalanx_mt4_parser::Locale::Dot);
        assert!(s.broker.raw.contains("Exness"));
        assert_eq!(s.header.total_trades, 70);
        // Cyrillic broker line round-trips intact.
        assert!(s.broker.raw.contains("Демо"), "broker raw: {}", s.broker.raw);
    } else {
        panic!("expected Single, got {parsed:?}");
    }
    insta::assert_json_snapshot!(parsed, {
        ".Single.trades" => "<70 trades>",
        ".Single.equity" => "<141 equity points>",
    });
}

#[test]
fn icmarkets_eurusd_2024_q3_second_decimal_dot_broker() {
    let bytes = fixture_bytes("icmarkets-eurusd-2024-q3.htm");
    let parsed = parse_report(&bytes).expect("parse");
    if let ParsedReport::Single(s) = &parsed {
        assert_eq!(s.locale, phalanx_mt4_parser::Locale::Dot);
        assert_eq!(s.header.symbol, "EURUSD");
        assert_eq!(s.header.total_trades, 50);
        assert!(s.broker.raw.contains("IC Markets-Demo02"));
    } else {
        panic!("expected Single, got {parsed:?}");
    }
    insta::assert_json_snapshot!(parsed, {
        ".Single.trades" => "<50 trades>",
        ".Single.equity" => "<101 equity points>",
    });
}

#[test]
fn alpari_eurusd_2024_q2_optimization() {
    let bytes = fixture_bytes("alpari-eurusd-2024-q2-optimization.htm");
    let parsed = parse_report(&bytes).expect("parse");
    match &parsed {
        ParsedReport::Optimization(o) => {
            assert!(o.summary.parameter_set_count >= 2);
            assert!(o.broker.raw.contains("Alpari") || o.broker.raw.is_empty());
        }
        other => panic!("expected Optimization, got {other:?}"),
    }
    insta::assert_json_snapshot!(parsed);
}
