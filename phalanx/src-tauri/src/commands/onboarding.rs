//! Onboarding state-machine commands (Plan 05 / RESEARCH §4.1 + §4.2).
//!
//! Server-authoritative. The frontend cannot reach `<MainAppShell />`
//! without `enter_main_app` returning `Ok(())`. Every advance in the
//! state machine is persisted to `app_settings` (UPDATE on id=1; never
//! INSERT — Pitfall E) and, where relevant, to the append-only
//! `compliance_log` table.

use chrono::Utc;
use phalanx_domain::{
    DemoBroker, Mt4InstallCandidate, OnboardingState, OnboardingStep, DISCLAIMER_VERSION,
};
use phalanx_repository::{compliance_log, settings};
use serde_json::json;
use tauri::{AppHandle, State};

use crate::app_state::AppState;
use crate::error::AppError;
use crate::services::{mt4_discovery, sample_fixture};

/// Read the current onboarding state. Frontend calls this on mount and
/// routes the wizard component off `state.step`.
#[tauri::command]
#[specta::specta]
pub async fn get_onboarding_state(
    state: State<'_, AppState>,
) -> Result<OnboardingState, AppError> {
    let s = settings::load(&state.db)
        .await
        .map_err(map_repo_error)?;
    Ok(OnboardingState {
        step: s.onboarding_step,
        disclaimer_acknowledged: s.disclaimer_acknowledged_at.is_some(),
        demo_broker_designated: s.demo_broker_designated_at.is_some(),
        mt4_paths_confirmed: s.mt4_install_root.is_some(),
        sample_fixture_imported: s.onboarding_step == OnboardingStep::Complete,
        tickdata_configured: s.tickdata_configured != 0,
    })
}

/// Acknowledge the disclaimer (COMPL-01 / ONBOARD-02). Persists the
/// timestamp + version to `app_settings`, advances the step machine to
/// `Mt4Paths`, and writes one `compliance_log` row.
#[tauri::command]
#[specta::specta]
pub async fn acknowledge_disclaimer(state: State<'_, AppState>) -> Result<(), AppError> {
    let now = Utc::now();
    settings::set_disclaimer_acknowledged(&state.db, now, DISCLAIMER_VERSION as i64)
        .await
        .map_err(map_repo_error)?;
    settings::set_onboarding_step(&state.db, OnboardingStep::Mt4Paths)
        .await
        .map_err(map_repo_error)?;
    compliance_log::record(
        &state.db,
        "disclaimer_ack",
        json!({
            "disclaimer_version": DISCLAIMER_VERSION,
            "ack_at": now.to_rfc3339(),
        }),
    )
    .await
    .map_err(map_repo_error)?;
    Ok(())
}

/// Trigger the assisted MT4 install scan (ONBOARD-01). Returns zero or
/// more candidates; the frontend renders cards + a manual file-picker
/// fallback button.
#[tauri::command]
#[specta::specta]
pub async fn scan_mt4_installs() -> Result<Vec<Mt4InstallCandidate>, AppError> {
    Ok(mt4_discovery::scan_known_locations())
}

/// Persist a user-confirmed MT4 install (ONBOARD-01). Validates strictly
/// (terminal.exe + Experts/ writable + tester/files/ exists), extends
/// the runtime FS scope so subsequent reads/writes succeed, persists
/// the validated paths, and advances to the demo-broker step.
#[tauri::command]
#[specta::specta]
pub async fn confirm_mt4_paths(
    app: AppHandle,
    state: State<'_, AppState>,
    candidate: Mt4InstallCandidate,
) -> Result<(), AppError> {
    let validated = mt4_discovery::validate(&candidate)?;
    mt4_discovery::extend_scope(&app, &validated)?;
    settings::set_mt4_paths(&state.db, &validated)
        .await
        .map_err(map_repo_error)?;
    settings::set_onboarding_step(&state.db, OnboardingStep::DemoBroker)
        .await
        .map_err(map_repo_error)?;
    Ok(())
}

/// **Phase 0 minimum demo dictionary** (RESEARCH §4.5). Phase 5 will
/// extend this with `ACCOUNT_TRADE_MODE` via the file bridge + a
/// broker-name pattern dictionary cross-check. Phase 0 enforces only
/// the cheapest of the three: substring match against `Server=`.
///
/// Pinned as a `pub const` so Phase 5 can extend without rewriting the
/// gate logic.
pub const DEMO_DICT: &[&str] = &[
    "demo", "Demo", "DEMO", "TEST", "Practice", "Sandbox", "-DEMO-",
];

/// `true` if `server` contains any substring from [`DEMO_DICT`].
fn looks_like_demo(server: &str) -> bool {
    DEMO_DICT.iter().any(|needle| server.contains(needle))
}

/// Persist the demo-broker designation (ONBOARD-03 / COMPL-03 belt-and-
/// braces). Phase 0 enforces the Server= substring check; live-pattern
/// servers are rejected at this gate.
#[tauri::command]
#[specta::specta]
pub async fn confirm_demo_broker(
    state: State<'_, AppState>,
    broker: DemoBroker,
) -> Result<(), AppError> {
    if !looks_like_demo(&broker.server) {
        return Err(AppError::Mt4PathInvalid(format!(
            "Server '{}' does not appear to be a demo broker. Phalanx supports demo accounts only — see the disclaimer.",
            broker.server
        )));
    }
    let now = Utc::now();
    settings::set_demo_broker(&state.db, &broker.account_id, &broker.server, now)
        .await
        .map_err(map_repo_error)?;
    settings::set_onboarding_step(&state.db, OnboardingStep::SampleFixture)
        .await
        .map_err(map_repo_error)?;
    compliance_log::record(
        &state.db,
        "demo_broker_designated",
        json!({
            "account_id": broker.account_id,
            "server": broker.server,
            "designated_at": now.to_rfc3339(),
        }),
    )
    .await
    .map_err(map_repo_error)?;
    Ok(())
}

/// One-click bundled sample-fixture import (ONBOARD-05). Resolves the
/// bundled `.htm` via `BaseDirectory::Resource`, hashes it, writes one
/// row to the Phase-0-temporary `placeholder_backtest_runs` table, and
/// advances the wizard to `Complete`.
#[tauri::command]
#[specta::specta]
pub async fn import_sample_fixture(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let _digest = sample_fixture::import_bundled(&app, &state).await?;
    settings::set_onboarding_step(&state.db, OnboardingStep::Complete)
        .await
        .map_err(map_repo_error)?;
    Ok(())
}

/// Server-authoritative chokepoint. The frontend MUST `await` this
/// command before rendering `<MainAppShell />`; on `OnboardingIncomplete`
/// the router falls back to the disclaimer screen so the user gets back
/// into the wizard. The reason string identifies which gate failed.
#[tauri::command]
#[specta::specta]
pub async fn enter_main_app(state: State<'_, AppState>) -> Result<(), AppError> {
    let s = settings::load(&state.db)
        .await
        .map_err(map_repo_error)?;
    if s.disclaimer_acknowledged_at.is_none() {
        return Err(AppError::OnboardingIncomplete("disclaimer".into()));
    }
    if s.demo_broker_designated_at.is_none() {
        return Err(AppError::OnboardingIncomplete("demo_broker".into()));
    }
    Ok(())
}

/// Map a `RepositoryError` into the host's `AppError`. Repeated in a
/// few command modules; keeping a per-module copy keeps each command
/// surface self-contained (no shared error helper crate yet).
fn map_repo_error(e: phalanx_repository::RepositoryError) -> AppError {
    match e {
        phalanx_repository::RepositoryError::Sqlx(s) => AppError::Db(s),
        phalanx_repository::RepositoryError::Migrate(m) => AppError::Migrate(m),
        phalanx_repository::RepositoryError::Io(io) => AppError::Io(io),
        phalanx_repository::RepositoryError::InvalidStoragePath(s) => AppError::Other(s),
        phalanx_repository::RepositoryError::Json(e) => {
            AppError::Other(format!("repository json error: {e}"))
        }
        // Plan 03-03 new variants — unlikely in onboarding path but exhaustive match.
        phalanx_repository::RepositoryError::MagicNamespaceExhausted => AppError::MagicExhausted,
        phalanx_repository::RepositoryError::MagicAllocationConflict { attempts } => {
            AppError::Other(format!("magic allocation conflict after {attempts} retries"))
        }
        phalanx_repository::RepositoryError::MagicNotFound { magic } => {
            AppError::Other(format!("magic number {magic} not found or revoked"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_like_demo_accepts_canonical_demo_servers() {
        assert!(looks_like_demo("ICMarkets-Demo"));
        assert!(looks_like_demo("Pepperstone-Demo"));
        assert!(looks_like_demo("XYZ-Practice"));
        assert!(looks_like_demo("Test-Sandbox"));
        assert!(looks_like_demo("Some-DEMO-Server"));
        assert!(looks_like_demo("ic-markets-demo"));
    }

    #[test]
    fn looks_like_demo_rejects_live_servers() {
        assert!(!looks_like_demo("ICMarkets-Live"));
        assert!(!looks_like_demo("Pepperstone-Real"));
        assert!(!looks_like_demo("OANDA"));
        assert!(!looks_like_demo(""));
    }
}
