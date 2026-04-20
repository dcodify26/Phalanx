//! Layered configuration via Figment (FOUND-06; RESEARCH §7.3).
//!
//! Merge order (later wins):
//!   1. `Serialized::defaults(Config::default())` — compiled defaults
//!   2. `Toml::file(<app_config_dir>/phalanx.toml)`  — user-edited file
//!   3. `Env::prefixed("PHALANX__").split("__")`     — env overrides
//!
//! Examples of valid env overrides:
//!   PHALANX__LOGGING__LEVEL=debug
//!   PHALANX__SCORING__WEIGHTS__LOG_R2=0.4
//!   PHALANX__FORWARD_TEST__POLL_INTERVAL_SECS=30
//!
//! Tests live in `config_test.rs` (declared from `lib.rs` as
//! `#[cfg(test)] mod config_test;`) and use `temp_env::with_var` +
//! `serial_test::serial` to mutate env vars deterministically without
//! racing other tests.

use std::path::PathBuf;

use figment::{
    providers::{Env, Format, Serialized, Toml},
    Figment,
};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    pub paths: PathsConfig,
    pub scoring: ScoringConfig,
    pub forward_test: ForwardTestConfig,
    pub logging: LoggingConfig,
    /// Plan 01-03 (INGEST-10) — tournament-mode policy knobs surfaced
    /// to the UI via `get_modelling_quality_floor`. Phase 2 will extend
    /// this with more fields (penalty curves, OOS-degradation thresholds,
    /// season cadence). Phase 1 ships only the modelling-quality floor.
    pub tournament: TournamentConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PathsConfig {
    /// Optional override for the MT4 install root. Set by Plan 05
    /// onboarding; usually empty.
    pub mt4_install_root: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ScoringConfig {
    pub weights: ScoringWeights,
}

/// Composite-score component weights. Phase 2 fills in real values;
/// Phase 0 ships placeholders so the config schema is stable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringWeights {
    pub log_r2: f64,
    pub sharpe: f64,
    pub sortino: f64,
    pub calmar: f64,
    pub ulcer: f64,
    pub monthly_consistency: f64,
    pub tail_risk_penalty: f64,
    pub oos_degradation_penalty: f64,
}

impl Default for ScoringWeights {
    fn default() -> Self {
        // Placeholder values; Phase 2 will calibrate against fixtures.
        Self {
            log_r2: 0.30,
            sharpe: 0.10,
            sortino: 0.10,
            calmar: 0.10,
            ulcer: 0.10,
            monthly_consistency: 0.10,
            tail_risk_penalty: 0.10,
            oos_degradation_penalty: 0.10,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForwardTestConfig {
    /// In v1, this field is READ AND IGNORED. The live code path
    /// does not exist (see COMPL-03 + RESEARCH §5.2 + §7.3). Setting
    /// `demo_only = false` has no effect; the runtime still refuses
    /// non-demo accounts because the AccountKind::Live variant is not
    /// defined and feature `live_unsafe` does not exist.
    ///
    /// We keep the field so v2's eventual live-trading release can
    /// flip the meaning without a config-file migration.
    pub demo_only: bool,
    pub poll_interval_secs: u64,
    pub statement_dir: Option<PathBuf>,
}

impl Default for ForwardTestConfig {
    fn default() -> Self {
        Self {
            demo_only: true,
            poll_interval_secs: 60,
            statement_dir: None,
        }
    }
}

/// Tournament-mode configuration (INGEST-10 + Phase 2 scope).
///
/// `modelling_quality_floor_pct` is the value the Lab UI uses to
/// badge ingested reports as "Lab-only" when their MT4 modelling
/// quality is below the floor. Phase 2's tournament submission gate
/// will reject below-floor reports; Phase 1 surfaces it as a UI hint
/// only.
///
/// Default of `90.0` matches the Phase 0 lock from RESEARCH §4 + the
/// `placeholder_runs.sql` migration's documented intent. Override via
/// the env var `PHALANX__TOURNAMENT__MODELLING_QUALITY_FLOOR_PCT`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TournamentConfig {
    pub modelling_quality_floor_pct: f64,
}

impl Default for TournamentConfig {
    fn default() -> Self {
        Self {
            modelling_quality_floor_pct: 90.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// One of: trace, debug, info, warn, error. Note this is informational
    /// only — `logging::init` reads `PHALANX_LOG` (env_filter syntax)
    /// directly. Future work (Phase 6 polish) can wire this through.
    pub level: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
        }
    }
}

impl Config {
    /// Load with the canonical merge order from a caller-supplied
    /// config dir. Tests pass a `TempDir`; the host passes
    /// `app.path().app_config_dir()?`.
    ///
    /// The TOML file is optional — if `<dir>/phalanx.toml` doesn't
    /// exist we just skip that layer (Figment's `Toml::file` is
    /// tolerant of missing files when chained via `merge`).
    pub fn load(app_config_dir: &std::path::Path) -> Result<Self, AppError> {
        let toml_path = app_config_dir.join("phalanx.toml");
        Figment::new()
            .merge(Serialized::defaults(Self::default()))
            .merge(Toml::file(toml_path))
            .merge(Env::prefixed("PHALANX__").split("__"))
            .extract()
            .map_err(AppError::ConfigLoad)
    }
}
