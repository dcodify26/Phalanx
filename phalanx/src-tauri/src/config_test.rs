//! Falsifying tests for the layered config loader. Each test uses
//! `temp_env::with_var(s)` to deterministically set/unset env vars
//! without racing other tests, plus `serial_test::serial` because
//! env-var mutation is process-global.
//!
//! These four tests prove the merge order:
//!   defaults → TOML → env  (env wins).

use crate::config::Config;
use serial_test::serial;
use std::fs;
use tempfile::TempDir;

#[test]
#[serial]
fn config_loader_env_override() {
    let dir = TempDir::new().unwrap();
    temp_env::with_var("PHALANX__LOGGING__LEVEL", Some("debug"), || {
        let cfg = Config::load(dir.path()).expect("config load");
        assert_eq!(cfg.logging.level, "debug");
    });
}

#[test]
#[serial]
fn config_loader_default_when_env_absent() {
    let dir = TempDir::new().unwrap();
    temp_env::with_var("PHALANX__LOGGING__LEVEL", None::<&str>, || {
        let cfg = Config::load(dir.path()).expect("config load");
        assert_eq!(cfg.logging.level, "info");
    });
}

#[test]
#[serial]
fn config_loader_toml_layer() {
    let dir = TempDir::new().unwrap();
    let toml_path = dir.path().join("phalanx.toml");
    fs::write(&toml_path, "[logging]\nlevel = \"warn\"\n").unwrap();
    temp_env::with_var("PHALANX__LOGGING__LEVEL", None::<&str>, || {
        let cfg = Config::load(dir.path()).expect("config load");
        assert_eq!(cfg.logging.level, "warn");
    });
}

#[test]
#[serial]
fn config_loader_env_beats_toml() {
    let dir = TempDir::new().unwrap();
    let toml_path = dir.path().join("phalanx.toml");
    fs::write(&toml_path, "[logging]\nlevel = \"warn\"\n").unwrap();
    temp_env::with_var("PHALANX__LOGGING__LEVEL", Some("debug"), || {
        let cfg = Config::load(dir.path()).expect("config load");
        assert_eq!(cfg.logging.level, "debug", "env must beat TOML");
    });
}

/// Plan 01-03 (INGEST-10) — `tournament.modelling_quality_floor_pct`
/// defaults to 90.0 and can be overridden via the canonical
/// PHALANX__SECTION__FIELD env var path.
#[test]
#[serial]
fn config_loader_tournament_floor_default_is_90() {
    let dir = TempDir::new().unwrap();
    temp_env::with_var(
        "PHALANX__TOURNAMENT__MODELLING_QUALITY_FLOOR_PCT",
        None::<&str>,
        || {
            let cfg = Config::load(dir.path()).expect("config load");
            assert_eq!(cfg.tournament.modelling_quality_floor_pct, 90.0);
        },
    );
}

#[test]
#[serial]
fn config_loader_tournament_floor_env_override() {
    let dir = TempDir::new().unwrap();
    temp_env::with_var(
        "PHALANX__TOURNAMENT__MODELLING_QUALITY_FLOOR_PCT",
        Some("80"),
        || {
            let cfg = Config::load(dir.path()).expect("config load");
            assert_eq!(cfg.tournament.modelling_quality_floor_pct, 80.0);
        },
    );
}
