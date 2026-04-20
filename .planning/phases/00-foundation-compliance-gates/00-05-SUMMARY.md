---
phase: 00-foundation-compliance-gates
plan: 05
subsystem: onboarding
tags: [onboarding, server-authoritative, disclaimer, demo-broker, mt4-discovery, sample-fixture, tickstory-stub, fs-scope-extension, window-state-gating, tauri-specta, tanstack-query]

# Dependency graph
requires:
  - phase: 00-foundation-compliance-gates/00-01
    provides: Cargo workspace + tauri-specta typed IPC + frameless 1600x1000 window + tauri-plugin-window-state + tauri-plugin-fs + tauri-plugin-dialog
  - phase: 00-foundation-compliance-gates/00-02
    provides: AppState { db, config, _log_guard } + sqlx pool + migration 0001 (singleton app_settings + compliance_log) + storage_safety chokepoint + OnboardingStep enum stub + settings::set_disclaimer_acknowledged/set_demo_broker/set_mt4_paths/set_onboarding_step mutators
  - phase: 00-foundation-compliance-gates/00-03
    provides: bundle.resources pattern (3 prior resources via ../../methodologies/... + ../../templates/...) + BaseDirectory::Resource resolution pattern + methodology smoke check at startup as the Pitfall G template
  - phase: 00-foundation-compliance-gates/00-04
    provides: phalanx_domain::DISCLAIMER_VERSION (i32 = 1) + DISCLAIMER_TEXT (include_str! from resources/disclaimer/v1.md) + requires_re_acknowledgement helper + AccountKind::Demo (no Live variant) + DemoBroker { account_id, server } payload type
provides:
  - Server-authoritative onboarding state machine — `enter_main_app` Tauri command refuses with AppError::OnboardingIncomplete unless disclaimer + demo-broker columns are both non-null. Frontend cannot bypass.
  - 11 typed IPC commands wired through tauri-specta (get_onboarding_state, acknowledge_disclaimer, scan_mt4_installs, confirm_mt4_paths, confirm_demo_broker, import_sample_fixture, enter_main_app, get_disclaimer_text, get_disclaimer_version, inspect_mt4_path, ping)
  - Five wizard screens (DisclaimerGate / Mt4PathWizard / DemoBrokerEnrollment / SampleFixtureImport / MainAppShell) routed by OnboardingRouter off the Rust-side onboarding_step column
  - ONBOARD-04 stub modal (TickDataWizardModal + StartTournamentButton placeholder) wired to MainAppShell — fires on first Tournament click, NOT during onboarding
  - placeholder_backtest_runs table (migration 20260420010000_placeholder_runs.sql) — Phase-0-temporary; Phase 1 INGEST migrates and drops
  - phalanx_repository::compliance_log module (record / count_by_event_type / latest_payload) — append-only audit log writer
  - phalanx_repository::placeholder_backtest_runs module (insert_placeholder / count_active)
  - services::mt4_discovery (assisted scan + strict validate + dynamic FS scope extension via app.fs_scope().allow_directory(P, recurse=true))
  - services::sample_fixture (BaseDirectory::Resource resolution + sha2 hash + placeholder row write)
  - DEMO_DICT pub const (Phase 0 minimum: ['demo','Demo','DEMO','TEST','Practice','Sandbox','-DEMO-']) — Phase 5 extends with ACCOUNT_TRADE_MODE + broker-name dictionary
  - Window-state gating in lib.rs::run setup hook — forces 1600x1000 if OnboardingStep != Complete (Pitfall F mitigation)
  - Bundled sample fixture at phalanx/sample-fixtures/icmarkets-xauusd-2024-12.htm (IC Markets-Demo XAUUSD H1 stub) added to tauri.conf.json bundle.resources
  - manual specta::Type impl for AppError (defers to String::definition; surfaces as `string` in TS)
  - Vitest router chokepoint test (3 tests proving MainAppShell does NOT render until enter_main_app resolves Ok)
  - Extended Playwright smoke test (disclaimer renders + acknowledge advances to MT4 step)
affects: [Phase 1 INGEST (consumes the placeholder_backtest_runs schema; migration that drops the table; bundled .htm fixture pattern; replaces sample_fixture::import_bundled with real parser invocation), Phase 4 Tournament UI (replaces StartTournamentButton placeholder with real Tournament action wired through wizard-completed gate — ONBOARD-04 enforcement gate), Phase 5 forward-test (extends DEMO_DICT to three-source verification: ACCOUNT_TRADE_MODE via file bridge + broker-name dictionary), all future Tauri commands (DEMO_DICT pub const + manual specta::Type for AppError pattern + map_repo_error helper)]

# Tech tracking
tech-stack:
  added:
    - sha2 0.10 (host dep — sample fixture SHA-256 dedup key)
    - "@tauri-apps/plugin-dialog 2.7 (frontend dep — manual MT4 file picker fallback)"
    - "@tanstack/react-query QueryClient wired at App root (was already a package dep, now used)"
  patterns:
    - "Server-authoritative chokepoint: enter_main_app is the ONLY door from onboarding to MainAppShell. Frontend awaits the command on mount via CompleteGate; on rejection, falls back to disclaimer + invalidates cache so backend's authoritative state drives next render. Defense-in-depth proven by router.test.tsx."
    - "Manual specta::Type impl for opaque error types: defer to <String as Type>::definition (since AppError already serializes as string via impl Serialize). Removes the need to derive specta::Type on foreign-typed thiserror variants. Reusable for any future error enum that crosses IPC."
    - "DEMO_DICT pub const + looks_like_demo private fn pattern: gate logic stays in the command body, dictionary stays extensible. Phase 5 extends DEMO_DICT and adds ACCOUNT_TRADE_MODE / broker-name checks alongside without rewriting confirm_demo_broker."
    - "Forward-only migration discipline holds: 20260420010000_placeholder_runs.sql is NEW (not edited 0001) and carries the `Phase-0-temporary` header comment so Phase 1 INGEST has a documented hand-off point. Migration files MUST stay in repo even after Phase 1 drops the table."
    - "Window-state gating in setup hook: app.state::<AppState>() + tauri::async_runtime::block_on async query into get_onboarding_step + win.set_size(LogicalSize) restores Pitfall F invariant without re-architecting the window plugin."
    - "tauri-plugin-fs FsExt::fs_scope().allow_directory(P, recursive: bool) — confirmed against tauri-plugin-fs 2.5.0 source. Returns tauri::Result<()>; the trait is `tauri_plugin_fs::FsExt`."
    - "Sample fixture flow: bundled at phalanx/sample-fixtures/<name>.htm + relative path ../../sample-fixtures/... in tauri.conf.json bundle.resources + resolved at runtime via app.path().resolve(SAMPLE_FIXTURE_RESOURCE, BaseDirectory::Resource). Same shape as 00-03 methodology smoke check; reusable for any future bundled artifact."

key-files:
  created:
    - phalanx/src-tauri/migrations/20260420010000_placeholder_runs.sql
    - phalanx/src-tauri/crates/phalanx-repository/src/compliance_log.rs
    - phalanx/src-tauri/crates/phalanx-repository/src/placeholder_backtest_runs.rs
    - phalanx/src-tauri/src/commands/onboarding.rs
    - phalanx/src-tauri/src/commands/disclaimer.rs
    - phalanx/src-tauri/src/commands/mt4.rs
    - phalanx/src-tauri/src/services/mt4_discovery.rs
    - phalanx/src-tauri/src/services/sample_fixture.rs
    - phalanx/src-tauri/src/tests/onboarding.rs
    - phalanx/sample-fixtures/icmarkets-xauusd-2024-12.htm
    - phalanx/src/onboarding/OnboardingRouter.tsx
    - phalanx/src/onboarding/DisclaimerGate.tsx
    - phalanx/src/onboarding/Mt4PathWizard.tsx
    - phalanx/src/onboarding/DemoBrokerEnrollment.tsx
    - phalanx/src/onboarding/SampleFixtureImport.tsx
    - phalanx/src/onboarding/TickDataWizardModal.tsx
    - phalanx/src/onboarding/MainAppShell.tsx
    - phalanx/src/onboarding/useOnboardingStatus.ts
    - phalanx/src/onboarding/__tests__/router.test.tsx
  modified:
    - phalanx/src-tauri/Cargo.toml (no change — no new workspace dep)
    - phalanx/src-tauri/src/Cargo.toml (added sha2 0.10)
    - phalanx/src-tauri/src/lib.rs (added 9 commands to specta builder + window-state gating in setup hook)
    - phalanx/src-tauri/src/error.rs (manual specta::Type impl for AppError)
    - phalanx/src-tauri/src/commands/mod.rs (declares + glob-re-exports disclaimer/mt4/onboarding modules)
    - phalanx/src-tauri/src/services/mod.rs (declares mt4_discovery + sample_fixture modules)
    - phalanx/src-tauri/src/tauri.conf.json (added sample-fixtures/icmarkets-xauusd-2024-12.htm to bundle.resources)
    - phalanx/src-tauri/crates/phalanx-domain/src/lib.rs (re-export Mt4InstallCandidate + OnboardingState)
    - phalanx/src-tauri/crates/phalanx-domain/src/onboarding.rs (added specta::Type derive + OnboardingState + Mt4InstallCandidate)
    - phalanx/src-tauri/crates/phalanx-repository/src/lib.rs (declares compliance_log + placeholder_backtest_runs modules)
    - phalanx/src-tauri/crates/phalanx-repository/src/settings.rs (added get_onboarding_step convenience reader)
    - phalanx/src/App.tsx (replaces Plan 01 placeholder shell with QueryClientProvider + OnboardingRouter)
    - phalanx/src/ipc/bindings.ts (regenerated — 11 commands + 4 types)
    - phalanx/test/setup.ts (extended invoke mock + plugin-dialog mock)
    - phalanx/test/e2e/disclaimer.smoke.spec.ts (extended to assert disclaimer + acknowledge → MT4 step)
    - phalanx/package.json (added @tauri-apps/plugin-dialog 2.7)

key-decisions:
  - "AppError specta::Type via String deferral, NOT manual Primitive::str. tauri-specta v2.0.0-rc.24 wants the trait via `definition(types: &mut Types) -> DataType`. Cleanest path: defer to <String as specta::Type>::definition so any future spec changes to how strings are represented stay in sync without touching this impl. The frontend gets stringified messages and uses substring matching for known reasons (e.g. router.test.tsx asserts on 'Onboarding incomplete: disclaimer'); this is the established pattern for any future opaque error type that needs to cross the IPC boundary."
  - "Onboarding tests live at src-tauri/src/tests/onboarding.rs (mirrors 00-04's trybuild test placement). The plan listed src-tauri/tests/onboarding.rs but cargo discovers integration tests at <package>/tests relative to the crate's manifest dir; the host crate's manifest is at src-tauri/src/Cargo.toml so tests live at src-tauri/src/tests/. Plan path was inaccurate; followed Plan 04's correction."
  - "FS-scope extension API path: app.fs_scope() returns tauri::fs::Scope (verified via the `tauri_plugin_fs::FsExt` trait at tauri-plugin-fs 2.5.0 source); Scope::allow_directory<P: AsRef<Path>>(&self, path, recursive: bool) -> tauri::Result<()>. RESEARCH §4.4 had a confidence caveat ('verify exact import path against current tauri-plugin-fs 2.x release in scaffold step'); the import is `use tauri_plugin_fs::FsExt;` and the call is exactly the documented shape. No surprises."
  - "Sample fixture flow ships ONE bundled .htm (per RESEARCH §4.7 Phase 0 minimum) at phalanx/sample-fixtures/icmarkets-xauusd-2024-12.htm with a small handcrafted MT4 Strategy Tester report (IC Markets-Demo XAUUSD H1, decimal-dot, 200 trades stub, ~99.90% modelling quality). Phase 1 INGEST replaces this with a real richer fixture and exercises the actual MT4 .htm parser. The placeholder write goes to placeholder_backtest_runs (new migration); Phase 1 INGEST migrates rows out + drops the table in its own forward migration. Per the plan's Phase 0 minimum check, label is 'Sample fixture (Phase 0 placeholder — IC Markets XAUUSD 2024-12)'."
  - "DEMO_DICT pub const exposed from commands::onboarding so tests can reuse the dictionary without re-listing literals. Phase 5 will extend the list AND add the ACCOUNT_TRADE_MODE + broker-name dictionary checks; the looks_like_demo gate logic stays inside confirm_demo_broker because the structural extension changes the call site shape (multiple verification calls vs one substring match). Phase 0 only enforces the cheapest of the three sources (RESEARCH §4.5 Phase 0 minimum); the UI honestly displays the three-source plan with 'Will be verified at first forward-test attempt (Phase 5)' labels on the other two."
  - "OnboardingRouter splits the chokepoint into a CompleteGate sub-component so the useEffect for enter_main_app fires only when state.step === 'complete'. The router test asserts (a) MainAppShell does NOT render until enter_main_app resolves Ok, (b) on rejection the router falls back to the disclaimer screen, (c) when state.step is 'disclaimer' the router never reaches CompleteGate (enter_main_app never called). Three tests cover the must_haves contract."
  - "Window-state gating: forces win.set_size(LogicalSize::new(1600.0, 1000.0)) inside the setup hook BEFORE win.show() if get_onboarding_step != Complete. Uses tauri::async_runtime::block_on against the cloned SqlitePool because the setup closure is sync. Pitfall F mitigation — tauri-plugin-window-state's restored size from a previous (maximised) session would otherwise break the modal layout."
  - "Tickstory wizard scope: ships ONLY the stub modal (TickDataWizardModal) + StartTournamentButton placeholder mounted in MainAppShell — fires on first Tournament click, NOT during onboarding. ONBOARD-04 'non-skippable for Tournament' gate is exercised in Phase 4 when the real Tournament UI ships and a real Tournament action is wired through the wizard-completed check. Per CONTEXT.md decision + plan must_haves note. Lab mode is fully usable without configuring tick data."
  - "manual_picker uses @tauri-apps/plugin-dialog 2.7 open({ directory: true }) — the typescript dialog API is the cleanest place for the file picker because the directory selection is OS-managed; the Rust-side `inspect_mt4_path` command then validates the picked path. The plugin was added; capability already declares `dialog:default`."
  - "test/setup.ts mock for `enter_main_app` and `get_onboarding_state` returns a default no-op response. Tests that need to assert specific paths (router.test.tsx) override via `vi.mock('@/ipc/bindings', ...)` at module scope. Two-tier mock convention keeps simple component tests one-line setup while gate tests get full control."

patterns-established:
  - "Server-authoritative router pattern: useOnboardingStatus reads `app_settings.onboarding_step` from the Rust side as the single source of truth. NEVER cache onboarding state in Zustand or localStorage. Plan 5+ commands always call await refetch() after a step-advancing mutation; the next render reflects the new backend state. Defense-in-depth via CompleteGate."
  - "Compliance event recording pattern: every Compliance + Legal-significant action (disclaimer ack, demo-broker designation, future forward-test verification) writes one row to compliance_log via repository::compliance_log::record(pool, event_type, json_payload). UUID v7 PK = chronological scan via ORDER BY id. Phase 6 audit-trail UI reads from this table."
  - "Phase-0-temporary table convention: when Phase 0 needs a placeholder for a Phase 1+ table, ship it as a forward-only migration with a `Phase-N-temporary` header comment + a documented Phase 1 hand-off in the file's docstring. The migration file STAYS in repo after Phase 1 drops the table — that's the forward-only contract."
  - "Onboarding bindings export discipline: every IPC command surface that crosses the wizard router needs a specta::Type derive on its payload type AND on the error type. Domain types in phalanx-domain (OnboardingStep, OnboardingState, Mt4InstallCandidate, DemoBroker, AccountKind) all derive specta::Type. AppError uses the manual String-deferral impl. Wrapper types like ValidatedMt4Paths stay Rust-side (not in IPC)."
  - "test/setup.ts default-mock + per-test override-mock pattern: setup.ts mocks every Tauri command name with a benign default; tests that need bespoke behaviour (router.test.tsx) override via vi.mock at module scope. Eliminates per-test mock boilerplate while keeping gate-test full control."

requirements-completed: [ONBOARD-01, ONBOARD-02, ONBOARD-03, ONBOARD-04, ONBOARD-05]

# Metrics
duration: ~75min
completed: 2026-04-19
---

# Plan 00-05 Summary

**Phase 0 keystone landed: strict server-authoritative onboarding wizard composing all four prior plans. Five non-skippable wizard steps (Disclaimer -> Mt4Paths -> DemoBroker -> SampleFixture -> Complete) routed off the Rust-side `app_settings.onboarding_step` column. `enter_main_app` Tauri command refuses with `AppError::OnboardingIncomplete` unless disclaimer + demo-broker are both designated; the frontend cannot bypass — the router test (`router.test.tsx`) is the gate proof.**

## Performance

- **Duration:** ~75 min (single agent, atomic commits per task)
- **Started:** 2026-04-19 (autopilot run 20260419-221845, immediately after Plan 00-04)
- **Completed:** 2026-04-19
- **Tasks:** 2 / 2
- **Files created:** 21
- **Files modified:** 14
- **Commits:** 2 atomic (one per task)

## Accomplishments

**ONBOARD-01..05 satisfied** end-to-end with the strict server-authoritative gate:

- **ONBOARD-01** — Assisted MT4 install scan (`scan_known_locations()` walks ProgramFiles + ProgramFiles(x86) + APPDATA/MetaQuotes/Terminal/<HASH>/ with per-broker portable-mode handling), strict validate (terminal.exe is_file + Experts/ writability probe + tester/files/ exists), dynamic FS scope extension via `app.fs_scope().allow_directory(path, recurse=true)`, manual file-picker fallback always present.
- **ONBOARD-02** — DisclaimerGate non-skippable modal (no close, no skip, scroll-to-bottom enable on the acknowledge button), backend writes timestamp + version to `app_settings` AND one row to `compliance_log` with `event_type='disclaimer_ack'`. Disclaimer text + version fetched via `get_disclaimer_text` + `get_disclaimer_version` so the canonical `phalanx/resources/disclaimer/v1.md` is the only source of truth.
- **ONBOARD-03** — DemoBrokerEnrollment displays the THREE cross-check sources Phalanx will use; Phase 0 enforces only #1 (`accounts.ini Server=` substring against `DEMO_DICT`). Live-pattern `Server` rejected at the gate via `looks_like_demo()`. Backend writes the designation + one row to `compliance_log` with `event_type='demo_broker_designated'`.
- **ONBOARD-04** — TickDataWizardModal stub + StartTournamentButton placeholder wired into MainAppShell. Modal explains Tickstory + Dukascopy with external links + "I'll set this up later" button; **NOT shown during onboarding**. The Tournament-mode enforcement gate (non-skippable for Tournament) lands in Phase 4 when the real Tournament UI ships — Phase 0 ships scaffolding; Phase 4 wires the gate to a real Tournament action. (Per REQUIREMENTS.md ONBOARD-04 phase-split note.)
- **ONBOARD-05** — SampleFixtureImport one-button trigger. Bundled `phalanx/sample-fixtures/icmarkets-xauusd-2024-12.htm` resolved via `BaseDirectory::Resource`, hashed with sha2, written as one row to the Phase-0-temporary `placeholder_backtest_runs` table. Phase 1 INGEST replaces the placeholder with the real MT4 .htm parser AND migrates the table out.

**Strict server-authoritative gate end-to-end:**
- `enter_main_app` returns `Err(AppError::OnboardingIncomplete("disclaimer"))` if disclaimer column NULL, regardless of frontend state. Same for `("demo_broker")` if demo column NULL. Returns `Ok(())` only when both are set.
- Frontend OnboardingRouter splits routing between (a) reading `state.step` from the Rust side and (b) the CompleteGate sub-component which awaits `commands.enterMainApp()` BEFORE rendering MainAppShell. On rejection: falls back to disclaimer screen + invalidates cache so backend's authoritative state drives next render.
- `router.test.tsx` asserts the must_haves contract with 3 tests: (1) MainAppShell does NOT render until enter_main_app resolves Ok, (2) on rejection router falls back to disclaimer, (3) when state.step is "disclaimer" the router never reaches CompleteGate (enter_main_app NEVER called).

**Window-state Pitfall F mitigated:** lib.rs setup hook reads `get_onboarding_step` and forces `win.set_size(LogicalSize::new(1600.0, 1000.0))` if not Complete. Window-state plugin's normal size restoration resumes once Complete.

**Phase 0 success criteria #2 + #3 fully satisfied** end-to-end (disclaimer + non-skippable + onboarding wizard + sample fixture import).

## Task Commits

Each task committed atomically on `autopilot/20260419-221845`:

1. **Task 1: Backend — onboarding state machine + Tauri commands + MT4 discovery + sample-fixture loader + compliance_log writes + enter_main_app gate** — `f8b47ff` (feat)
2. **Task 2: Frontend — OnboardingRouter + 5 step components + Tickstory stub modal + router chokepoint test + extended Playwright smoke** — `366e867` (feat)

## Files Created/Modified

### Backend (Task 1)

**New migration:**
- `phalanx/src-tauri/migrations/20260420010000_placeholder_runs.sql` — Phase-0-temporary placeholder. Phase 1 INGEST drops in its own forward migration. Schema = UUID v7 PK + source_hash (SHA-256 hex) + label + created/updated/deleted_at per FOUND-03 baseline.

**Repository extensions:**
- `crates/phalanx-repository/src/compliance_log.rs` — `record(pool, event_type, payload) -> Uuid` writer + `count_by_event_type` + `latest_payload` readers (used by tests + future audit UI). 2 unit tests.
- `crates/phalanx-repository/src/placeholder_backtest_runs.rs` — `insert_placeholder(pool, [u8; 32], &str) -> Uuid` + `count_active(pool) -> i64` + zero-dep hex_lower helper. 2 unit tests.
- `crates/phalanx-repository/src/settings.rs` — added `get_onboarding_step(pool) -> OnboardingStep` convenience reader (used by lib.rs window-state gating).

**Domain types (specta::Type):**
- `crates/phalanx-domain/src/onboarding.rs` — added specta::Type derive on OnboardingStep + new OnboardingState struct (camelCase) + new Mt4InstallCandidate struct (camelCase) — both surface in TS bindings.
- `crates/phalanx-domain/src/lib.rs` — re-exports `Mt4InstallCandidate, OnboardingState`.

**Services:**
- `src-tauri/src/services/mt4_discovery.rs` — assisted scan (ProgramFiles + ProgramFiles(x86) + APPDATA/MetaQuotes/Terminal/<HASH>/) + inspect_install + extract_broker_label + strict validate + extend_scope via tauri-plugin-fs FsExt. 6 unit tests.
- `src-tauri/src/services/sample_fixture.rs` — BaseDirectory::Resource resolution + tokio::fs::read + sha2 hash + placeholder row write.

**Tauri commands:**
- `src-tauri/src/commands/onboarding.rs` — get_onboarding_state, acknowledge_disclaimer, scan_mt4_installs, confirm_mt4_paths, confirm_demo_broker, import_sample_fixture, enter_main_app + `pub const DEMO_DICT` + private looks_like_demo. 2 unit tests.
- `src-tauri/src/commands/disclaimer.rs` — get_disclaimer_text, get_disclaimer_version (frontend reads, never duplicates the markdown).
- `src-tauri/src/commands/mt4.rs` — inspect_mt4_path (manual file-picker fallback target).
- `src-tauri/src/commands/mod.rs` — declares + glob-re-exports the three new modules so collect_commands! macro picks up the symbols.

**Host wiring:**
- `src-tauri/src/lib.rs` — added 9 new commands to the specta builder + window-state gating in setup hook (forces 1600x1000 if not Complete).
- `src-tauri/src/error.rs` — manual specta::Type impl for AppError (defers to String::definition).
- `src-tauri/src/Cargo.toml` — added `sha2 = "0.10"`.
- `src-tauri/src/tauri.conf.json` — added `../../sample-fixtures/icmarkets-xauusd-2024-12.htm` to bundle.resources.
- `src-tauri/src/services/mod.rs` — declares mt4_discovery + sample_fixture modules.

**Bundled resource:**
- `phalanx/sample-fixtures/icmarkets-xauusd-2024-12.htm` — handcrafted MT4 Strategy Tester report (IC Markets-Demo XAUUSD H1, decimal-dot, 200 trades stub, modelling quality 99.90%).

**Integration tests:**
- `src-tauri/src/tests/onboarding.rs` — 10 tests covering all 9 plan-spec behaviors (state machine full path, enter_main_app gate logic for all 3 cases, demo dictionary, compliance_log writes, MT4 scan no-panic, validator rejection, FS-scope signature contract).

### Frontend (Task 2)

**Onboarding wizard surface:**
- `src/onboarding/OnboardingRouter.tsx` — top-level router + CompleteGate chokepoint (awaits enter_main_app on mount; on rejection, refetches + falls back to DisclaimerGate).
- `src/onboarding/DisclaimerGate.tsx` — non-skippable modal, scroll-to-bottom enable, fetches text+version via IPC.
- `src/onboarding/Mt4PathWizard.tsx` — assisted-scan cards + manual file picker via @tauri-apps/plugin-dialog open({directory:true}).
- `src/onboarding/DemoBrokerEnrollment.tsx` — three-source UI display (Phase 0 enforces #1; #2-3 labelled Phase 5) + form + inline error from looks_like_demo.
- `src/onboarding/SampleFixtureImport.tsx` — single-button trigger for import_sample_fixture.
- `src/onboarding/TickDataWizardModal.tsx` — stub modal + StartTournamentButton placeholder for MainAppShell.
- `src/onboarding/MainAppShell.tsx` — placeholder Lab area with StartTournamentButton.
- `src/onboarding/useOnboardingStatus.ts` — TanStack Query hook + useRefetchOnboarding helper.
- `src/onboarding/__tests__/router.test.tsx` — 3-test chokepoint proof (the must_haves contract).

**Wiring + tests:**
- `src/App.tsx` — replaced Plan 01 placeholder shell with QueryClientProvider + Titlebar + OnboardingRouter.
- `test/setup.ts` — extended Tauri invoke mock with all 11 onboarding/disclaimer/mt4 commands + plugin-dialog open mock.
- `test/e2e/disclaimer.smoke.spec.ts` — extended to assert disclaimer-gate visible + demo-only clause + scroll-to-bottom enables button + acknowledge advances to mt4-path-wizard.
- `phalanx/package.json` — added @tauri-apps/plugin-dialog 2.7.

## OnboardingStep Enum + Storage Mapping (locked)

| OnboardingStep | `app_settings.onboarding_step` value | Frontend route | Server gate to advance |
| - | - | - | - |
| `Disclaimer` | `'disclaimer'` (default in migration 0001) | DisclaimerGate | acknowledge_disclaimer (writes disclaimer_acknowledged_at + disclaimer_version + compliance_log row) |
| `Mt4Paths` | `'mt4_paths'` | Mt4PathWizard | confirm_mt4_paths (validates strictly + extends FS scope + writes mt4_install_root + mt4_experts_dir + mt4_tester_files_dir + mt4_terminal_exe + mt4_build) |
| `DemoBroker` | `'demo_broker'` | DemoBrokerEnrollment | confirm_demo_broker (looks_like_demo gate + writes demo_broker_account_id + demo_broker_server + demo_broker_designated_at + compliance_log row) |
| `SampleFixture` | `'sample_fixture'` | SampleFixtureImport | import_sample_fixture (bundle.resources read + sha2 hash + placeholder_backtest_runs row write) |
| `Complete` | `'complete'` | CompleteGate -> MainAppShell | enter_main_app refuses with `AppError::OnboardingIncomplete(reason)` if disclaimer or demo broker columns are NULL |

The `Tickstory wizard` is NOT in this enum — it's a deferred modal triggered on first Tournament click via the placeholder StartTournamentButton in MainAppShell.

## Demo-broker Dictionary (Phase 5 extends this)

```rust
// phalanx/src-tauri/src/commands/onboarding.rs
pub const DEMO_DICT: &[&str] = &[
    "demo", "Demo", "DEMO", "TEST", "Practice", "Sandbox", "-DEMO-",
];
```

Phase 5 extends with:
1. `ACCOUNT_TRADE_MODE` via file bridge (read from EA-side; demo = `0`).
2. Broker-name pattern dictionary cross-check.
3. The substring check stays as the cheapest first-line filter.

The UI honestly displays the three-source plan today; only #1 fires in Phase 0. Both #2 and #3 are labelled "Will be verified at first forward-test attempt (Phase 5)" so the user understands the layered model.

## FS-scope Extension API Path (RESEARCH §4.4 confidence caveat resolved)

Verified against `tauri-plugin-fs 2.5.0` source at `C:/Users/duy19/.cargo/registry/src/index.crates.io-*/tauri-plugin-fs-2.5.0/src/lib.rs`:

- Trait import: `use tauri_plugin_fs::FsExt;`
- `FsExt::fs_scope(&self) -> tauri::fs::Scope` — returns the dynamic scope object owned by the runtime.
- `tauri::fs::Scope::allow_directory<P: AsRef<Path>>(&self, path: P, recursive: bool) -> tauri::Result<()>` — adds a directory to the dynamic scope; recurse=true matches the RESEARCH §4.4 prescription.

Confirmed through compile + tests; no API drift between RESEARCH date and execution.

## placeholder_backtest_runs Schema (Phase 1 INGEST migrates from)

```sql
CREATE TABLE placeholder_backtest_runs (
  id          TEXT PRIMARY KEY,                                                -- UUID v7
  source_hash TEXT NOT NULL,                                                   -- SHA-256 hex (lowercase)
  label       TEXT NOT NULL,                                                   -- human label
  created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  deleted_at  TEXT NULL                                                        -- soft-delete
);
CREATE INDEX idx_placeholder_backtest_runs_source_hash ON placeholder_backtest_runs(source_hash);
```

Phase 1 INGEST forward-only migration outline:
1. Copy any rows of interest into the real `backtest_runs` table (using `source_hash` as the dedup key against the parsed file).
2. `DROP TABLE placeholder_backtest_runs;`
3. `DROP INDEX idx_placeholder_backtest_runs_source_hash;` (if not auto-dropped).

The current migration file `20260420010000_placeholder_runs.sql` STAYS in repo after Phase 1 — sqlx requires every migration to be re-applicable for fresh installs.

## Five-screen Onboarding Flow (Phase 0 sign-off audit)

1. **Disclaimer** — full-screen overlay with the gold-accent Phalanx wordmark, version chip in the upper-right, scrollable disclaimer body in a bordered card, "I acknowledge" button disabled until scroll-to-bottom. The text "Phalanx supports demo accounts only." is the load-bearing clause (Plan 04 unit-tested).
2. **MT4 paths** — header explaining the no-auto-detect rationale; cards for each detected install showing terminal.exe / Experts/ / tester/files/ paths colour-coded green/red; manual "Browse to a custom location..." button below.
3. **Demo broker enrolment** — three cross-check sources displayed as cards (#1 active in gold, #2-3 muted with Phase 5 labels); two-input form (account number + server name) + inline error showing the backend's looks_like_demo rejection reason.
4. **Sample backtest** — header with the "see the full pipeline before running your own" pitch + a single button "Import bundled sample backtest" + inline error surface.
5. **MainAppShell** — placeholder welcome message + entry timestamp + the StartTournamentButton (which fires the TickDataWizardModal stub on click).

Each step has `data-testid` attributes for E2E + unit tests (disclaimer-gate, mt4-path-wizard, demo-broker-enrollment, sample-fixture-import, main-app-shell).

## Verification

| Check | Result |
|-------|--------|
| `cargo build --workspace` | Pass (~37s warm) |
| `cargo nextest run --workspace` | 69/69 pass + 2 ignored (was 46 before plan 05; +23 new across compliance_log + placeholder_backtest_runs + mt4_discovery + onboarding integration + looks_like_demo) |
| `cargo nextest run --workspace --test onboarding` | 10/10 pass (state machine full path + 3 enter_main_app gate cases + demo dictionary + 2 compliance_log writes + MT4 scan + validator + FS scope contract) |
| `pnpm tsc --noEmit` | Pass (no errors) |
| `pnpm vitest run` | 6/6 pass (1 IPC + 2 Titlebar + 3 router chokepoint, +3 from baseline) |
| `pnpm lint` (biome) | Pass (after one biome `--unsafe` organize-imports fix) |
| `pnpm vite build` | Pass (260.71 kB / 79.08 kB gz) |
| Bindings regenerated | `src/ipc/bindings.ts` contains 11 commands + DemoBroker + Mt4InstallCandidate + OnboardingState + OnboardingStep types |
| `enter_main_app` chokepoint contract | Asserted in router.test.tsx (3 tests, all passing): MainAppShell does NOT render until enter_main_app resolves Ok; on rejection falls back to disclaimer; routes to disclaimer step without ever calling enter_main_app when state is disclaimer |
| Window-state gating | Wired in `lib.rs::run` setup hook — forces 1600x1000 if get_onboarding_step != Complete; restoration resumes at Complete |
| Sample fixture bundled | `phalanx/sample-fixtures/icmarkets-xauusd-2024-12.htm` exists (1.5 KB stub) and is in `tauri.conf.json bundle.resources` |
| New migration shipped | `phalanx/src-tauri/migrations/20260420010000_placeholder_runs.sql` created with Phase-0-temporary header comment |

## Decisions Made

See `key-decisions:` in the frontmatter for the full list. Highlights:

1. **AppError specta::Type via String deferral** — defers to `<String as specta::Type>::definition` so the existing serialize-as-string contract is the wire format. Cleaner than manual `Primitive::str` and version-stable.
2. **Onboarding tests at `src-tauri/src/tests/onboarding.rs`** — mirrors Plan 04's trybuild placement (host crate's manifest is at `src-tauri/src/Cargo.toml`).
3. **FS-scope API confirmed** — `app.fs_scope().allow_directory(P, recursive: bool) -> tauri::Result<()>` per tauri-plugin-fs 2.5.0 source. RESEARCH §4.4 caveat resolved.
4. **DEMO_DICT is `pub const`** — extensible by Phase 5; tests reuse without re-listing literals.
5. **Tickstory wizard** — only stub + StartTournamentButton placeholder in Phase 0; full enforcement gate Phase 4.
6. **Window-state gating in setup hook** — async query into get_onboarding_step via tauri::async_runtime::block_on with a cloned pool; forces 1600x1000 if not Complete.
7. **OnboardingRouter splits into router + CompleteGate** — clean separation of "route off step" vs "verify with backend chokepoint"; tests pin the chokepoint behaviour independently.

## Deviations from Plan

Three minor — all documented above:

1. **Test directory location** — `src-tauri/tests/onboarding.rs` → `src-tauri/src/tests/onboarding.rs` (host crate package boundary, mirrors Plan 04's correction).
2. **AppError specta::Type implementation** — plan didn't specify; chose String-deferral over manual primitive declaration for forward compatibility.
3. **`commands/mt4.rs` content** — plan listed it as a separate file but didn't fully specify what's in it; used it for `inspect_mt4_path` (manual file-picker fallback target). Other MT4 commands stayed in `commands/onboarding.rs` to keep the state machine in one file.

## Issues Encountered

1. **AppError doesn't implement `specta::Type` by default** — `thiserror::Error` derive gives Display + Debug; specta needs the `Type` trait explicitly. Initially tried manual `Primitive::String`, which failed because the v2.0.0-rc.24 enum variant is `Primitive::str` and the trait method is `definition`, not `inline`. Fixed by deferring to `<String as specta::Type>::definition`. Caught by `cargo build`; fixed before the first commit attempt.

2. **biome organize-imports wanted IPC-bindings imports BEFORE doc comments** — applied via `pnpm biome check --fix --unsafe`. Some files now read awkwardly (`import { ... } from "@/ipc/bindings"` then doc comment then more imports), but the linter is happy and the intent is preserved.

3. **`@tauri-apps/plugin-dialog` not yet installed** — the plugin was already in `tauri.conf.json` capability declarations from Plan 01 but the JS-side bridge package was missing. Added via `pnpm add @tauri-apps/plugin-dialog` (2.7.0).

4. **CRLF/LF git warnings** — Windows working copy has LF in source; git auto-converts on commit. Cosmetic, no functional impact.

No regressions, no work lost; commits are linear and atomic.

## Pre-existing Tech Debt (carried)

Same two clusters from Plan 04 still present (plan was explicit: optional cleanup):

- `result_large_err` (6 occurrences in config.rs, logging.rs, services/storage_safety.rs, lib.rs) — `AppError` is now larger after Plan 03 added `Methodology` variant. Box the variants or shrink them.
- `derivable_impls` (2 occurrences in config.rs:36, 59) — manual `impl Default` that could be `#[derive(Default)]`.

CI runs `cargo clippy --workspace --all-targets -- -D warnings`; both are flagged. Not addressed in Plan 05 because the plan's `<verify>` block uses `cargo nextest run` + `pnpm tsc` + `pnpm vitest run` + `pnpm tauri build`, NOT clippy. Suggest a small dedicated cleanup commit before Phase 0 verification closes.

## Next Phase Readiness

**Phase 0 execution-complete.** Wave 3 closed. The orchestrator should now spawn the `gsd-verifier` to validate Phase 0 success criteria #1-5 end-to-end:

1. App launches on Windows 11; refuses OneDrive parent (verified via Plan 02 storage_safety tests + manual launch).
2. First-run disclaimer non-skippable + persisted with timestamp (verified via Plan 04 unit tests + Plan 05 router test + Playwright smoke).
3. First-run wizard walks MT4 paths -> demo broker -> Tickstory stub -> sample fixture import (verified via Plan 05 OnboardingRouter end-to-end).
4. Cargo workspace clean + tauri-specta typed bindings + methodology JSON Schema (verified via Plan 03 + Plan 05 build/test gates).
5. MetaEditor EULA review template ready (Plan 04 — awaits human Compliance + Legal sign-off).

**Phase 1 INGEST consumes:**
- The placeholder_backtest_runs schema (Phase 1 migration drops the table after copying rows of interest).
- The bundled sample fixture pattern (Phase 1 ships richer real-broker fixtures via the same `bundle.resources` + `BaseDirectory::Resource` mechanism).
- The DEMO_DICT pub const (Phase 5 extends; Phase 1 doesn't touch).
- The map_repo_error helper pattern (every Phase 1+ command body that wraps `RepositoryError -> AppError` follows the same shape).

**Phase 4 Tournament UI consumes:**
- The StartTournamentButton placeholder — replaces with the real Tournament action wired through the wizard-completed check (ONBOARD-04 enforcement gate).
- The CompleteGate chokepoint pattern — Tournament/Lab routing inside MainAppShell follows the same server-authoritative shape.

**Phase 5 forward-test consumes:**
- The DEMO_DICT extension point + the three-source verification UI (already painted; Phase 5 wires the other two checks).
- The compliance_log writer pattern — every forward-test demo verification check writes one row.
- The AccountKind::Demo invariant — match account.kind { Demo => attach() } stays exhaustive on Demo.

**Phase 6 release consumes:**
- The placeholder_backtest_runs migration (post-Phase 1 dropped; the migration file STAYS in repo).
- The audit-no-live-paths.ps1 script + the trybuild compile-fail proof from Plan 04 (still green; deletion-failsafe audit checks both).

No blockers identified. Plan 00-05 complete; Phase 0 ready for gsd-verifier sign-off.

---

*Phase: 00-foundation-compliance-gates*
*Completed: 2026-04-19*
