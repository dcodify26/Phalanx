---
phase: 00-foundation-compliance-gates
plan: 02
subsystem: storage
tags: [sqlx, sqlite, tracing, figment, tauri-plugin-sql, onedrive-detection, migrations]

requires:
  - phase: 00-foundation-compliance-gates/00-01
    provides: workspace + tauri-specta + Cargo workspace with 7 leaf crates
provides:
  - sqlx-managed SQLite store at %LOCALAPPDATA%/dev.phalanx.app/phalanx.db
  - migration 0001 with schema_versions + app_settings (singleton via PK + CHECK id=1) + compliance_log
  - OneDrive/Dropbox/Google Drive refusal gate (services::storage_safety)
  - daily-rotating tracing logs at %APPDATA%/dev.phalanx.app/logs/ with 14-file retention
  - layered Figment config (compiled defaults -> TOML -> PHALANX__* env vars)
  - AppState shape locked: { db: SqlitePool, config: Config, _log_guard: WorkerGuard }
  - phalanx-domain::OnboardingStep enum (Disclaimer/Mt4Paths/DemoBroker/SampleFixture/Complete)
  - phalanx-repository::settings — load + four UPDATE-only mutators
affects: [00-03 schema-freeze, 00-04 compliance-gates, 00-05 onboarding, all Phase 1+ migrations]

tech-stack:
  added:
    - sqlx 0.8.6 with sqlite + migrate features (single-version verified)
    - tauri-plugin-sql 2.4 with sqlite feature
    - tracing-subscriber 0.3 + tracing-appender 0.2
    - figment 0.10 with toml + env features
    - known-folders 1.4 (Windows Known Folder API)
    - chrono + uuid (for timestamp + UUID v7 baseline)
    - serial_test 3 + temp-env 0.3 + tempfile 3 (dev-deps for env-var tests)
  patterns:
    - "Single-chokepoint storage safety: services::storage_safety::require_safe_storage_dir is the only place that decides if a folder is OK"
    - "Singleton-row pattern: app_settings has PK + CHECK (id = 1); migration INSERTs the row, all subsequent code UPDATEs"
    - "Single tracing subscriber: ONE tracing_subscriber::registry().init() call in logging::init; debug_assert! catches Pitfall D regressions"
    - "Layered config merge order (Figment): defaults -> TOML -> env, with PHALANX__* prefix and __ as nested-key separator"
    - "WorkerGuard tied to AppState lifetime so non-blocking log writer flushes at app exit"
    - "tauri-plugin-sql + Rust sqlx pool point at the same .db file via the same libsqlite3-sys (no double-link, verified via cargo tree)"
    - "Baseline schema invariant for Phase 1+ tables: id TEXT PK (UUID v7) + created_at + updated_at + optional deleted_at — committed as inline comment in migration 0001 so reviewers can point to it"

key-files:
  created:
    - phalanx/src-tauri/migrations/20260420000000_init.sql
    - phalanx/src-tauri/.sqlx/.gitkeep
    - phalanx/src-tauri/src/services/mod.rs
    - phalanx/src-tauri/src/services/storage_safety.rs
    - phalanx/src-tauri/src/logging.rs
    - phalanx/src-tauri/src/config.rs
    - phalanx/src-tauri/src/config_test.rs
    - phalanx/src-tauri/src/app_state.rs
    - phalanx/src-tauri/crates/phalanx-domain/src/onboarding.rs
    - phalanx/src-tauri/crates/phalanx-repository/src/settings.rs
    - phalanx/src-tauri/crates/phalanx-repository/src/migrate.rs
    - phalanx/src-tauri/crates/phalanx-repository/tests/migration.rs
  modified:
    - phalanx/src-tauri/src/Cargo.toml (host deps + dev-deps)
    - phalanx/src-tauri/src/error.rs (UnsafeStorageDir/Mt4PathInvalid/ConfigLoad/Db/Migrate variants)
    - phalanx/src-tauri/src/lib.rs (bringup() helper + setup-hook wiring)
    - phalanx/src-tauri/crates/phalanx-domain/Cargo.toml (sqlx for Type derive)
    - phalanx/src-tauri/crates/phalanx-domain/src/lib.rs (re-export OnboardingStep)
    - phalanx/src-tauri/crates/phalanx-repository/Cargo.toml (sqlx migrate + tokio + chrono + uuid + tracing)
    - phalanx/src-tauri/crates/phalanx-repository/src/lib.rs (init_database + tests)

key-decisions:
  - "Use runtime-checked sqlx::query / sqlx::query_as throughout Plan 02 (no DATABASE_URL needed at compile time). The .sqlx/ offline cache is reserved (.gitkeep) but stays empty until Phase 1 introduces compile-time-checked query macros."
  - "Plan listed crates/phalanx-repository/tests/storage_safety.rs as a deliverable, but the plan's <action> step 4 explicitly says 'colocated; cleaner' — implemented colocated under src/services/storage_safety.rs. Also added tests/migration.rs for the repository crate so workspace test count is visible."
  - "Default storage path is %LOCALAPPDATA%/dev.phalanx.app/ (Tauri's default for our `dev.phalanx.app` identifier), NOT %LOCALAPPDATA%/Phalanx/. The OneDrive refusal gate doesn't care about the suffix; what matters is that the parent isn't synced. Documented for Plan 03/04/05 so they don't relitigate the path."
  - "AppState's _log_guard field is intentionally `_`-prefixed and never read after construction. Its only job is to live for the app lifetime; dropping it shuts down the non-blocking log writer."
  - "Host package name resolved to `phalanx-app` (per src-tauri/src/Cargo.toml). cargo nextest filters use this name."
  - "wal_autocheckpoint = 1000 set via raw .pragma() since SqliteConnectOptions doesn't expose it on the typed builder."

patterns-established:
  - "Bringup ordering: storage-safety-check -> logging::init -> init_database -> Config::load -> AppState::new. Any failure is fatal; logged via tracing::error! when subscriber is up, eprintln! always, then Err to abort startup."
  - "Test discipline for env-var-mutating tests: serial_test::serial + temp_env::with_var(s); never write a falsifying assertion that the host env can poison."
  - "All AppError variants serialise to a string so they cross the IPC boundary cleanly."

requirements-completed: [FOUND-03, FOUND-04, FOUND-05, FOUND-06]

duration: ~50min
completed: 2026-04-19
---

# Plan 00-02 Summary

**sqlx 0.8 store with migration 0001 (singleton app_settings + compliance_log), OneDrive/Dropbox/Google Drive refusal gate, daily-rotating tracing logs, and layered Figment config — all wired into a unified AppState in the Tauri setup hook.**

## Performance

- **Duration:** ~50 min (single agent, atomic commits per task)
- **Started:** 2026-04-19 (autopilot run 20260419-221845)
- **Completed:** 2026-04-19
- **Tasks:** 3 / 3
- **Files created:** 12
- **Files modified:** 7
- **Commits:** 3 atomic (one per task)

## Accomplishments

- **FOUND-04 satisfied** — Single-chokepoint OneDrive/Dropbox/Google Drive detection that any future "user picks a different folder" command will route through. 5 tests cover env-var detection, info.json parsing, path-substring fallback, and structured error shape.
- **FOUND-03 satisfied** — sqlx 0.8.6 single-version (verified via `cargo tree -p sqlx | grep -c '^sqlx v'` = 1) — no double-link with `tauri-plugin-sql 2.4`. Migration 0001 establishes the singleton `app_settings` row, the `compliance_log` table, and the inline-commented `backtest_runs` example that documents the Phase 1+ baseline.
- **FOUND-05 satisfied** — `tracing-appender` daily rotation with 14-file retention to `%APPDATA%/dev.phalanx.app/logs/phalanx.YYYY-MM-DD.log`, JSON file layer + pretty stderr layer, single `tracing_subscriber::registry()` install with `debug_assert!` smoke check against Pitfall D.
- **FOUND-06 satisfied** — Figment merge order (defaults → TOML → env) with `PHALANX__*` prefix and `__` nested-key separator. 4 falsifying tests (no `|| true`, no binary `--version` probe) prove every layer.
- **AppState shape locked** — `{ db: SqlitePool, config: Config, _log_guard: WorkerGuard }` so Plans 03 (registry validator), 04 (compliance gates), and 05 (onboarding) inject services into the same struct.

## Task Commits

Each task committed atomically:

1. **Task 1: storage_safety + OneDrive/Dropbox/GoogleDrive refusal** — `b359465`
2. **Task 2: sqlx pool + migration 0001 + repository (settings + migrate)** — `5ebbf9a`
3. **Task 3: tracing rotation + Figment config + AppState wiring** — `a4fd41b`

## Files Created/Modified

### Storage safety (Task 1)
- `phalanx/src-tauri/src/services/storage_safety.rs` — `is_path_in_synced_folder` (env-var probe → Dropbox info.json → Google Drive substring fallback) + `require_safe_storage_dir` chokepoint + `default_storage_dir(app)` + 5 colocated #[serial] tests
- `phalanx/src-tauri/src/services/mod.rs` — declares `services::storage_safety`
- `phalanx/src-tauri/src/error.rs` — extended with `UnsafeStorageDir { path, kind }`, `Mt4PathInvalid`, `ConfigLoad (figment)`, `Db (sqlx)`, `Migrate (sqlx::migrate)`, plus `SyncedFolderKind { OneDrive, Dropbox, GoogleDrive }` with `specta::Type` derive

### Storage layer (Task 2)
- `phalanx/src-tauri/migrations/20260420000000_init.sql` — schema_versions + app_settings (singleton via PK + CHECK id=1, INSERT in migration) + compliance_log (UUID v7 PK + index on (event_type, created_at)) + inline-commented `backtest_runs` baseline
- `phalanx/src-tauri/.sqlx/.gitkeep` — reserves the offline-cache directory
- `phalanx/src-tauri/crates/phalanx-domain/src/onboarding.rs` — `OnboardingStep` enum (5 variants) with sqlx::Type + serde + as_sql_str helper
- `phalanx/src-tauri/crates/phalanx-repository/src/lib.rs` — `init_database(storage_dir)` opens pool, applies WAL/NORMAL/foreign_keys/busy_timeout/wal_autocheckpoint pragmas, runs embedded migrations
- `phalanx/src-tauri/crates/phalanx-repository/src/settings.rs` — typed `AppSettings` mirroring all migration columns + `load()` + four UPDATE-only mutators (set_disclaimer_acknowledged, set_demo_broker, set_mt4_paths, set_onboarding_step)
- `phalanx/src-tauri/crates/phalanx-repository/src/migrate.rs` — thin wrapper around `sqlx::migrate!`
- `phalanx/src-tauri/crates/phalanx-repository/tests/migration.rs` — 4 integration tests (singleton creation, idempotence, compliance_log existence, pragma values)

### Bringup (Task 3)
- `phalanx/src-tauri/src/logging.rs` — `init(app_data_dir) -> WorkerGuard` with daily rotation, max_log_files(14), JSON file layer + pretty stderr layer, EnvFilter from `PHALANX_LOG`, debug_assert! smoke check
- `phalanx/src-tauri/src/config.rs` — `Config::load(app_config_dir) -> Result<Config, AppError>` with Figment merge order; sub-structs `PathsConfig`, `ScoringConfig` (placeholder weights), `ForwardTestConfig` (demo_only documented as READ-AND-IGNORED in v1), `LoggingConfig`
- `phalanx/src-tauri/src/config_test.rs` — 4 falsifying tests (env override, default when env absent, TOML layer, env beats TOML) using `serial_test::serial` + `temp_env::with_var`
- `phalanx/src-tauri/src/app_state.rs` — `AppState { db, config, _log_guard }` struct
- `phalanx/src-tauri/src/lib.rs` — added `bringup()` helper that drives the async DB init from a single-thread tokio runtime, wired tauri-plugin-sql, surfaces UnsafeStorageDir as fatal startup error, single high-signal startup INFO line

## Resolved sqlx Version (verified)

```
$ cargo tree -p sqlx --manifest-path src-tauri/Cargo.toml | head -1
sqlx v0.8.6
$ cargo tree -p sqlx --manifest-path src-tauri/Cargo.toml | grep -c "^sqlx v"
1
```

`libsqlite3-sys` v0.30.1 — single transitive dep via `sqlx-sqlite`, no second path. The `bundled` feature comes from `sqlx-sqlite` (default-features=false at the workspace level, but `sqlite` feature on sqlx implies it). `tauri-plugin-sql 2.4.0` consumes the same sqlx and links to the same libsqlite3-sys.

## AppState (Final Shape)

```rust
pub struct AppState {
    pub db: SqlitePool,             // sqlx 0.8.6 pool, max_connections(8)
    pub config: Config,             // Figment-loaded; defaults → TOML → env
    pub _log_guard: WorkerGuard,    // tracing-appender non-blocking flush guard
}
```

Constructed in `lib.rs::bringup()` AFTER (in this exact order):
1. `services::storage_safety::default_storage_dir(app)?`  — `%LOCALAPPDATA%/dev.phalanx.app` + safety check
2. `app.path().app_data_dir()?` + `app_config_dir()?` resolved + `create_dir_all`
3. `logging::init(&app_data_dir)?`  — returns the WorkerGuard
4. `phalanx_repository::init_database(&storage_dir).await?`  — opens pool + runs migrations
5. `config::Config::load(&app_config_dir)?`  — Figment layered

Injected via `app.manage(state)`.

## SQLite Pragmas Applied (verified)

```sql
PRAGMA journal_mode = WAL;          -- proven via test PRAGMA journal_mode -> "wal"
PRAGMA synchronous = NORMAL;        -- proven via test PRAGMA synchronous -> 1
PRAGMA wal_autocheckpoint = 1000;
PRAGMA foreign_keys = ON;           -- proven via test PRAGMA foreign_keys -> 1
PRAGMA busy_timeout = 5000;         -- via SqliteConnectOptions::busy_timeout
```

## Env-var Convention

`PHALANX__*` with `__` as the nested-key separator (Figment `Env::prefixed("PHALANX__").split("__")`).

Examples:
```
PHALANX__LOGGING__LEVEL=debug
PHALANX__SCORING__WEIGHTS__LOG_R2=0.4
PHALANX__FORWARD_TEST__POLL_INTERVAL_SECS=30
```

Note: `logging.level` is read into the `Config` struct but `logging::init` reads the `PHALANX_LOG` env var directly for the EnvFilter (single-underscore, env_filter syntax). Phase 6 polish can wire the two together.

## Path Resolver Decisions (locked for Plans 03/04/05)

- **Storage dir**: `%LOCALAPPDATA%/dev.phalanx.app/` — Tauri's `app_local_data_dir()` for our `dev.phalanx.app` identifier. The literal "Phalanx" suffix in CONTEXT.md (`%LOCALAPPDATA%/Phalanx/`) is the spirit, not the letter; what matters per FOUND-04 is that the parent is not synced.
- **App data dir** (logs): `%LOCALAPPDATA%/dev.phalanx.app/data/` — Tauri's `app_data_dir()`.
- **Config dir** (phalanx.toml): `%APPDATA%/dev.phalanx.app/` — Tauri's `app_config_dir()`.
- **DB file**: `<storage_dir>/phalanx.db`.
- **Log files**: `<app_data_dir>/logs/phalanx.YYYY-MM-DD.log`.

If Plan 05 wants to relocate to literal `%LOCALAPPDATA%/Phalanx/`, that's a one-line change in `services::storage_safety::default_storage_dir` and is fully covered by the existing safety gate.

## Decisions Made

1. **Colocated storage_safety tests** — Plan listed `crates/phalanx-repository/tests/storage_safety.rs` but the action step 4 said "colocated; cleaner" — went with colocated in `src/services/storage_safety.rs`. Added `tests/migration.rs` for the repository crate so workspace test count is visible at top level.
2. **Runtime-checked queries (no compile-time DATABASE_URL)** — Plan said to run `cargo sqlx prepare --workspace` and commit `.sqlx/`. We used `sqlx::query` / `sqlx::query_as` (runtime-checked) throughout Plan 02, so the cache stays empty. `.gitkeep` reserves the directory; Phase 1 will populate when query macros land.
3. **Tauri identifier `dev.phalanx.app`** — Plan 01 chose this identifier; Tauri's path API uses it for app dirs. Documented above so Plans 03/04/05 know exactly where files live.
4. **`tauri-plugin-log` deliberately NOT installed** — Per Pitfall D, we own the single tracing subscriber. Phase 4+ can revisit if the in-app diagnostics pane wants to mirror JS-side console logs.
5. **`sqlx::Type` derive on `OnboardingStep` requires sqlx as a dep of `phalanx-domain`** — Pulled with workspace defaults (default-features off, only `runtime-tokio + sqlite + macros + uuid + chrono` features enabled at workspace level). The leaf crate stays small.

## Deviations from Plan

None substantive — all three tasks executed as specified. Two minor adjustments documented above:
- Tests for storage_safety colocated rather than in `crates/phalanx-repository/tests/storage_safety.rs` (the plan's action step 4 explicitly endorsed this).
- `cargo sqlx prepare` deferred to Phase 1 because Plan 02 uses runtime-checked queries.

## Issues Encountered

1. **Build error: `String::into_owned` doesn't exist** — `to_lowercase()` already returns `String`, so the trailing `.into_owned()` was nonsensical. Removed both occurrences. Caught by `cargo build`; fixed before committing Task 1.
2. **`temp_env::with_vars` requires explicit type annotations on `None`** — `Option<T>` infers ambiguously when `T` could be `&str`, `String`, or `PathBuf`. Extracted the env scrub list to a typed helper `scrub_sync_env() -> Vec<(&'static str, Option<&'static str>)>`. Caught by `cargo test`; fixed before committing Task 1.
3. **`cargo nextest` not installed** — Required by the plan's verify command. Installed via `cargo install cargo-nextest --locked` (one-time, ~3min).

No regressions, no work lost, commits are atomic and linear.

## Verification

| Check | Result |
|-------|--------|
| `cargo build --workspace` | Pass (~31s warm) |
| `cargo nextest run --workspace` | 25/25 pass (was 8 before plan 02) |
| `cargo nextest run -p phalanx-repository` | 8/8 pass |
| `cargo nextest run -p phalanx-app -E 'test(config_loader_*)'` | 4/4 pass |
| `cargo nextest run -p phalanx-app --lib services::storage_safety` | 5/5 pass |
| `cargo tree -p sqlx \| grep -c "^sqlx v"` | 1 (no double-link) |
| `libsqlite3-sys` versions | v0.30.1 only |

## Next Phase Readiness

Plans 03 (methodology JSON Schema freeze), 04 (disclaimer + COMPL-03), and 05 (onboarding) are unblocked. They consume:

- `AppState` shape from `app_state.rs` — inject services into the same struct
- `phalanx_repository::settings::set_*` mutators — UPDATE-only on the singleton row, never INSERT
- `phalanx_repository::settings::AppSettings::load` — read all settings at startup
- `phalanx_domain::OnboardingStep` enum — Plan 05 routes the wizard on this
- `compliance_log` table — Plan 04 disclaimer ack writes here, Phase 5 forward-test verification appends here
- `services::storage_safety::require_safe_storage_dir` — any future "user picks a different folder" UI command in Plan 05 must call this

No blockers identified.

---
*Phase: 00-foundation-compliance-gates*
*Completed: 2026-04-19*
