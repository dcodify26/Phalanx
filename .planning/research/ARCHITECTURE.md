# Architecture Research

**Domain:** Local-first Tauri desktop app — Rust core + React/Vite frontend, SQLite persistence, MT4 ingestion + MQL4 generation, tournament + forward-test orchestration
**Researched:** 2026-04-19
**Confidence:** HIGH (Tauri/Rust patterns, vertical-slice ordering); MEDIUM (specific MT4 .htm parsing edge cases — to be hardened in Vertical 1)

---

## Executive Architecture Summary

Phalanx is a **single-process Tauri 2.x desktop app** with three durable layers:

1. **React/Vite UI layer** (TypeScript) — read-only-by-default, dispatches typed Tauri commands, subscribes to Tauri events for live updates.
2. **Rust core** — owns all business logic, file I/O, parsing, scoring, MQL4 templating, SQLite, and the forward-test poller. The UI never touches the file system or DB directly.
3. **SQLite store** — single source of truth for traders, methodologies, strategies, backtest_runs, trade_log, tournament_seasons, scores, forward_test_runs. UUID PKs and `created_at`/`updated_at`/`deleted_at` on every row from day one.

**The methodology YAML registry is the API contract** between the Rust core's three creative subsystems — the MQL4 generator, the scoring engine, and the procedural trader pool. It is loaded at startup, validated against a frozen JSON Schema, and held in an `Arc<RwLock<MethodologyRegistry>>`. Once frozen for v1, schema changes force regenerator + scoring rewrites — so this contract is the single most important architectural artifact in the project.

**Vertical-slice build order** is non-negotiable: ship one trader → one MT4 report → one parsed result → one scored row → one row on the leaderboard before building the second methodology, the second template, or the batch orchestrator. The horizontal-layer trap (build all parsers, then all scorers, then all generators, then all UI) is the single biggest risk for a project of this surface area.

---

## Standard Architecture

### System Overview

```
┌──────────────────────────────────────────────────────────────────────────┐
│                       FRONTEND (React 18 + Vite + TS)                    │
│                                                                          │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────────┐    │
│  │Tournament│ │Leaderboard│ │ Trader  │ │Methodology│ │ Forward-Test │    │
│  │   UI     │ │           │ │ Detail  │ │  Editor  │ │  Dashboard   │    │
│  └────┬─────┘ └─────┬─────┘ └────┬────┘ └────┬─────┘ └──────┬───────┘    │
│       │             │            │           │              │             │
│  ┌────┴─────────────┴────────────┴───────────┴──────────────┴────────┐   │
│  │           Zustand stores (UI state) + TanStack Query              │   │
│  │           (server-state cache for Rust query commands)            │   │
│  └────────────────────────────┬──────────────────────────────────────┘   │
└───────────────────────────────┼──────────────────────────────────────────┘
                                │
        ┌───── tauri-specta typed commands ───────┐
        │     (request/response, async)            │
        │                                          │
        │      ─── Tauri events ────────►           │
        │     (push: backtest progress,             │
        │      leaderboard delta, FT tick)          │
        ▼                                          ▼
┌──────────────────────────────────────────────────────────────────────────┐
│                       RUST CORE (tokio runtime)                          │
│                                                                          │
│  ┌─────────────────────────  Command Layer  ─────────────────────────┐   │
│  │   src-tauri/src/commands/  — thin async wrappers, no logic        │   │
│  └────────────────────────────┬──────────────────────────────────────┘   │
│                               │                                          │
│  ┌─────────────────────────  Service Layer  ─────────────────────────┐   │
│  │  ingest_service │ scoring_service │ tournament_service │           │   │
│  │  generator_service │ forward_test_service │ methodology_service    │   │
│  └────────────────────────────┬──────────────────────────────────────┘   │
│                               │                                          │
│  ┌──────────────  Domain Crates (workspace members)  ─────────────────┐  │
│  │                                                                    │  │
│  │  phalanx-mt4-parser   phalanx-mql4-gen   phalanx-scoring           │  │
│  │  phalanx-tournament   phalanx-methodology   phalanx-domain         │  │
│  │  phalanx-repository (sqlx wrappers)                                │  │
│  └────────────────────────────┬──────────────────────────────────────┘  │
│                               │                                          │
│  ┌──────  Cross-cutting: tracing │ config (Figment) │ error model  ──┐   │
│  └────────────────────────────┬──────────────────────────────────────┘   │
└───────────────────────────────┼──────────────────────────────────────────┘
                                │
              ┌─────────────────┼─────────────────┐
              ▼                 ▼                 ▼
     ┌────────────────┐ ┌─────────────┐ ┌─────────────────────┐
     │  SQLite (sqlx) │ │ MT4/Experts/│ │ MT4 Demo statements │
     │  phalanx.db    │ │  *.mq4      │ │ (.htm polling dir)  │
     │  + WAL mode    │ │ (write-out) │ │                     │
     └────────────────┘ └─────────────┘ └─────────────────────┘
                                ▲                 ▲
                                │                 │
                          MetaTrader 4 (external — user-driven Strategy
                          Tester runs + demo account export)
```

### Component Responsibilities

| Component | Owns | Talks To |
|-----------|------|----------|
| **React UI** | Rendering, user input, optimistic UI, charting | Command Layer (request), Tauri events (subscribe) |
| **Zustand stores** | Ephemeral UI state (selected trader, modal open, season filter) | UI components only |
| **TanStack Query** | Server-state cache of Rust query results, invalidation, retries | Command Layer |
| **Command Layer (`commands/`)** | `#[tauri::command]` async wrappers, JSON↔Rust marshalling, auth/disclaimer gate | Service Layer |
| **Service Layer (`services/`)** | Use-case orchestration, transaction boundaries, event emission | Domain Crates, Repository, Tauri AppHandle |
| **`phalanx-mt4-parser`** | `.htm` Strategy Tester report → typed `BacktestReport` | Pure crate, no I/O |
| **`phalanx-mql4-gen`** | `Methodology + TraderSpec` → compilable `.mq4` source string | Pure crate, no I/O |
| **`phalanx-scoring`** | `BacktestReport` → composite score (Log R², Sharpe, Sortino, Calmar, Ulcer, monthly consistency) | Pure crate, no I/O |
| **`phalanx-tournament`** | Season state machine, submission gates, top-3 selection, OOS-degradation enforcement | Pure crate, no I/O |
| **`phalanx-methodology`** | YAML loading, JSON Schema validation, hot-reload (debounced), versioning | tokio fs, notify crate (file watcher for v1.5+ — startup-only for v1) |
| **`phalanx-domain`** | Shared types: `Trader`, `Methodology`, `Strategy`, `Score`, `Season`, `BacktestReport`, `TradeLog` | None — leaf crate everyone depends on |
| **`phalanx-repository`** | sqlx queries, connection pool, migrations, soft-delete helpers | SQLite via sqlx |
| **`forward_test_service`** | Polls demo statement directory, parses, updates equity tracking, emits FT events | Parser, Repository, Tauri events |
| **SQLite store** | All persistent state | Only reached via `phalanx-repository` |
| **`methodologies/` dir** | Versioned YAML files (git-diffable) | Read by `phalanx-methodology` at startup |
| **`MT4/Experts/` dir** | Generator write target | Written by `generator_service` |
| **MT4 statement dir** | Forward-test poll source | Read by `forward_test_service` poller |

**Key invariant:** every domain crate is a *pure* library — no `tokio`, no file I/O, no SQLite. I/O lives in the service layer. This means every domain crate is unit-testable in milliseconds with no fixtures beyond strings and structs, and the parser/generator/scorer can be reused in CLI tools or future v2 cloud workers without modification.

---

## Recommended Project Structure

```
phalanx/
├── src-tauri/                          # Rust backend (Tauri host)
│   ├── Cargo.toml                      # Workspace root
│   ├── tauri.conf.json                 # FS allowlist, window config, CSP
│   ├── build.rs                        # tauri-build + tauri-specta export
│   ├── migrations/                     # sqlx migration files (timestamped)
│   │   ├── 20260101000000_init.sql
│   │   └── 20260102000000_seasons.sql
│   ├── src/
│   │   ├── main.rs                     # Tauri Builder, AppState init, command registry
│   │   ├── app_state.rs                # AppState { db_pool, methodology_registry, config }
│   │   ├── config.rs                   # Figment loader: TOML + env override
│   │   ├── error.rs                    # AppError (thiserror) → serializable for IPC
│   │   ├── events.rs                   # Typed event payloads (BacktestProgress, FtTick, etc.)
│   │   ├── commands/                   # IPC surface — ONE file per feature area
│   │   │   ├── mod.rs
│   │   │   ├── ingest.rs               # ingest_backtest_report, list_ingested
│   │   │   ├── generator.rs            # generate_eas_for_season, preview_mq4
│   │   │   ├── tournament.rs           # start_season, get_leaderboard, advance_season
│   │   │   ├── methodology.rs          # list_methodologies, save_methodology, validate_yaml
│   │   │   ├── trader.rs               # list_traders, get_trader_detail
│   │   │   ├── forward_test.rs         # start_ft, get_ft_dashboard, stop_ft
│   │   │   └── settings.rs             # get_config, set_mt4_path, etc.
│   │   ├── services/                   # Use-case orchestration, transaction scope
│   │   │   ├── ingest_service.rs
│   │   │   ├── scoring_service.rs
│   │   │   ├── tournament_service.rs
│   │   │   ├── generator_service.rs
│   │   │   ├── forward_test_service.rs
│   │   │   └── methodology_service.rs
│   │   └── lib.rs                      # re-exports for testability
│   └── crates/                         # Workspace members (pure libs)
│       ├── phalanx-domain/             # Shared types, no deps
│       ├── phalanx-mt4-parser/         # .htm → BacktestReport
│       │   ├── src/
│       │   │   ├── lib.rs
│       │   │   ├── locale.rs           # Decimal-comma vs dot, date formats
│       │   │   ├── columns.rs          # Broker column-order detection
│       │   │   └── extract.rs          # Trades, equity curve, summary metrics
│       │   └── tests/
│       │       └── fixtures/           # 5+ broker .htm samples (committed)
│       ├── phalanx-mql4-gen/           # Methodology+Trader → .mq4
│       │   ├── src/
│       │   │   ├── lib.rs
│       │   │   ├── templates/          # Tera templates (.mq4.tera)
│       │   │   ├── strategies/         # Per-family generation logic
│       │   │   └── render.rs
│       │   └── tests/
│       │       └── golden/             # Snapshot-tested .mq4 outputs
│       ├── phalanx-scoring/            # Composite score
│       │   ├── src/
│       │   │   ├── lib.rs
│       │   │   ├── log_r2.rs
│       │   │   ├── sharpe.rs
│       │   │   ├── sortino.rs
│       │   │   ├── calmar.rs
│       │   │   ├── ulcer.rs
│       │   │   ├── consistency.rs
│       │   │   └── composite.rs        # Weighted composite (config-driven)
│       │   └── tests/
│       ├── phalanx-tournament/         # Season state machine
│       ├── phalanx-methodology/        # YAML registry + JSON Schema
│       │   ├── src/
│       │   │   ├── lib.rs
│       │   │   ├── schema.rs           # JSON Schema (frozen for v1)
│       │   │   ├── loader.rs
│       │   │   └── registry.rs         # Arc<RwLock<...>>
│       └── phalanx-repository/         # sqlx wrappers, soft-delete helpers
│
├── src/                                # React frontend
│   ├── main.tsx
│   ├── App.tsx
│   ├── routes/                         # Route components
│   │   ├── Tournament.tsx
│   │   ├── Leaderboard.tsx
│   │   ├── TraderDetail.tsx
│   │   ├── MethodologyEditor.tsx
│   │   ├── BatchOrchestration.tsx
│   │   ├── ForwardTestDashboard.tsx
│   │   ├── HallOfFame.tsx
│   │   └── Settings.tsx
│   ├── components/                     # Shared UI (cards, charts, tables)
│   │   ├── EquityChart.tsx             # uvCharts/uPlot wrapper
│   │   ├── Leaderboard/
│   │   ├── TraderCard/
│   │   └── DisclaimerGate.tsx          # First-run modal
│   ├── ipc/                            # Generated by tauri-specta
│   │   └── bindings.ts                 # Typed command client
│   ├── stores/                         # Zustand
│   │   ├── tournamentStore.ts
│   │   ├── uiStore.ts
│   │   └── ftStore.ts
│   ├── hooks/                          # TanStack Query hooks per command
│   │   ├── useLeaderboard.ts
│   │   ├── useTrader.ts
│   │   └── useFtDashboard.ts
│   ├── events/                         # Tauri event subscriptions
│   │   └── useBacktestProgress.ts
│   ├── styles/                         # Phalanx brand tokens (CSS)
│   └── lib/                            # Pure utils
│
├── methodologies/                      # YAML registry — git-tracked, diffable
│   ├── _schema.json                    # Frozen JSON Schema
│   ├── ict-silver-bullet.v1.yaml
│   ├── smc-bos.v1.yaml
│   ├── snr-mtf-tl.v1.yaml
│   ├── wyckoff-accumulation.v1.yaml
│   ├── donchian-breakout.v1.yaml
│   ├── bollinger-mr.v1.yaml
│   ├── ema-ribbon.v1.yaml
│   ├── harmonic-gartley.v1.yaml
│   └── engulfing-pin-bar.v1.yaml
│
├── config/
│   └── phalanx.toml                    # MT4 paths, scoring weights, log level
│
├── docs/                               # Architecture decisions, MQL4 notes
└── README.md
```

### Structure Rationale

- **`src-tauri/crates/` workspace**: Pure domain crates with zero `tokio`/I/O dependencies. Tests run in milliseconds. Each crate is a standalone library that future v2 cloud workers can reuse without rewrites. Cargo workspace gives shared `target/` cache and one `cargo test` for everything.
- **`commands/` is a thin layer**: One file per feature area. Each `#[tauri::command]` is 5-15 lines: deserialize, call service, serialize. No business logic. This makes commands trivially testable and tauri-specta export clean.
- **`services/` is the I/O layer**: Owns `sqlx::Transaction`, `AppHandle` for event emission, file paths from config. This is where "ingest a report" actually means "open transaction → call parser → call scorer → insert rows → commit → emit event."
- **`methodologies/` at repo root**: Git-tracked YAML, diffable, reviewable in PRs. The frozen `_schema.json` is the contract — schema changes are major-version bumps with explicit migration paths.
- **`migrations/` next to `src-tauri/`**: sqlx convention; file-prefix timestamps make ordering deterministic and merge conflicts impossible.
- **Frontend `ipc/` directory**: All Rust↔TS calls flow through generated `bindings.ts`. No raw `invoke()` calls scattered in components — that destroys type safety and refactorability.
- **Frontend `events/` separated from `hooks/`**: TanStack Query handles request/response (pull); Tauri events handle push (progress bars, FT ticks). Mixing them in the same hook obscures the contract.

---

## Architectural Patterns

### Pattern 1: Pure-Domain + I/O-Service Split

**What:** Domain crates are 100% pure functions and types. All I/O (DB, FS, time, event emission) lives in `src-tauri/src/services/`.

**When to use:** Always, for every domain concept (parser, scorer, generator, tournament rules).

**Trade-offs:**
- **Pro:** Tests run in <1s for the entire domain layer. Refactoring is fearless. Future v2 reuse is free.
- **Pro:** When the parser breaks on a new broker locale, you don't need to spin up SQLite or Tauri to reproduce — just pass a string.
- **Con:** Slight indirection — service must read file, then call parser, rather than parser reading the file itself. Worth it.

**Example:**
```rust
// crates/phalanx-mt4-parser/src/lib.rs — PURE
pub fn parse_report(html: &str, hint: LocaleHint) -> Result<BacktestReport, ParseError> { /* ... */ }

// src-tauri/src/services/ingest_service.rs — I/O
pub async fn ingest_report(state: &AppState, path: &Path) -> Result<Uuid, AppError> {
    let html = tokio::fs::read_to_string(path).await?;
    let report = phalanx_mt4_parser::parse_report(&html, LocaleHint::Auto)?;
    let score = phalanx_scoring::composite(&report, &state.config.scoring_weights);
    let mut tx = state.db.begin().await?;
    let id = phalanx_repository::backtest::insert(&mut tx, &report, &score).await?;
    tx.commit().await?;
    state.app_handle.emit("leaderboard-updated", LeaderboardDelta { id })?;
    Ok(id)
}
```

### Pattern 2: Methodology Registry as Frozen API Contract

**What:** YAML files validated against a versioned JSON Schema at startup. Loaded into `Arc<RwLock<MethodologyRegistry>>`. Every methodology has explicit `schema_version` and `methodology_version` fields. Generator, scorer, and trader pool all consume this registry; they never re-parse YAML.

**When to use:** Always — this is the architectural keystone. Three subsystems depend on the same shape; that shape is the contract.

**Trade-offs:**
- **Pro:** Schema-first design forces clarity about what a "methodology" is before any code is written.
- **Pro:** Adding a methodology = adding a YAML file. No code change. No recompile.
- **Con:** Schema changes are expensive (force regenerator + scoring + trader-pool rewrites). Therefore: **freeze the schema before Vertical 2 begins.**

**Example schema fields (frozen target):**
```yaml
schema_version: 1
id: ict-silver-bullet
methodology_version: 1
display_name: "ICT Silver Bullet"
family: "ict"
inspired_by: { name: "Inner Circle Trader", citations: ["https://..."] }
session_filter: { london_killzone: true, ny_killzone: true }
entry_logic:
  type: "fvg_retest"
  parameters:
    fvg_min_pips: 5
    confirmation: "displacement_candle"
risk:
  stop_method: "structure"
  rr_target: 2.0
  max_risk_pct: 1.0
mql4_template: "ict-silver-bullet.v1"   # Maps to a Tera template
scoring_hints:
  expected_trades_per_month: { min: 2, max: 12 }
  expected_drawdown_pct: { max: 15 }
```

### Pattern 3: Tauri Events for Push, Commands for Pull

**What:** Rust → frontend updates use `app_handle.emit()` for things the user didn't request (backtest progress, FT tick, leaderboard delta). User-initiated reads use `#[tauri::command]` returning typed JSON.

**When to use:**
- **Events (push)**: backtest batch progress (10 of 50 reports parsed), forward-test equity tick, methodology hot-reload notification, season transition.
- **Commands (pull)**: get leaderboard, list traders, save methodology, generate EAs.

**Trade-offs:**
- **Pro:** Pull commands cache cleanly in TanStack Query. Push events update Zustand stores without polling.
- **Pro:** No HTTP polling overhead.
- **Con:** Event payloads must be `Serialize` and version-stable; treat them like a public API.

**Example:**
```rust
// Service emits typed event after every report processed
#[derive(Serialize, Type)]
struct BatchProgress { season_id: Uuid, completed: u32, total: u32 }

state.app_handle.emit("batch-progress", BatchProgress { season_id, completed, total })?;
```
```typescript
// Frontend subscribes once, store updates via Zustand
useEffect(() => {
  const unlisten = listen<BatchProgress>("batch-progress", (e) => {
    useBatchStore.getState().setProgress(e.payload);
  });
  return () => { unlisten.then(f => f()); };
}, []);
```

### Pattern 4: Vertical-Slice Build Order (mandatory)

**What:** Each phase ships a thin end-to-end slice — UI button → command → service → domain → DB → event → UI update — for a single trader/methodology/feature, before broadening.

**When to use:** Every phase of v1.

**Trade-offs:**
- **Pro:** Forces every layer to be touched immediately; integration bugs surface in day one, not month three.
- **Pro:** The product is demoable from Vertical 1 onward.
- **Con:** Some throwaway scaffolding (e.g., a single-button "Ingest Report" UI in V1 that gets replaced by batch UI in V3). Worth it.

### Pattern 5: Demo-Only Enforcement Gate (cross-cutting)

**What:** A `DemoEnforcement` middleware that wraps any forward-test command. Every connection attempt checks the account flag; if the flag is anything other than `Demo`, the command returns `AppError::DemoOnly` and emits a security-log event.

**When to use:** Every forward-test surface — UI account selector, FT poller initialization, statement ingestion.

**Trade-offs:**
- **Pro:** Compliance-mandated; legal cover.
- **Pro:** Single chokepoint, easy to audit.
- **Con:** Slight ceremony on every FT command; do not let it leak into the rest of the app.

**Example:**
```rust
fn ensure_demo(account: &Account) -> Result<(), AppError> {
    if account.kind != AccountKind::Demo {
        tracing::error!(account_id = %account.id, "live-account refused");
        return Err(AppError::DemoOnly);
    }
    Ok(())
}
```

### Pattern 6: Single Async Runtime, sqlx + tokio Throughout

**What:** Every Tauri command is `async`. The Rust core uses tokio's runtime (Tauri provides this). sqlx connection pool is shared via `AppState`. CPU-heavy work (parsing 100MB .htm, scoring 10k trades) uses `tokio::task::spawn_blocking` to avoid blocking the runtime.

**When to use:**
- `async`: all I/O (file read, DB query, event emit).
- `spawn_blocking`: HTML parsing of large files, score computation over long trade vectors.

**Trade-offs:**
- **Pro:** Scales naturally to batch operations (parallel parse of 50 reports).
- **Con:** `spawn_blocking` has a default thread cap; for batch ingest, configure the blocking pool explicitly via `tokio::runtime::Builder` if needed (likely not for single-user desktop scale).

---

## Data Flow

### Flow 1: Generate-and-Ingest (the core loop)

```
User clicks "Generate EAs for Season 7"
    ↓
Frontend: useGenerateEAs() → invoke("generate_eas_for_season", { seasonId })
    ↓
commands/generator.rs::generate_eas_for_season
    ↓
generator_service::generate(season_id):
    → repository: load Season, list Trader+Methodology pairs
    → for each pair:
        → mql4_gen::render(methodology, trader_spec) → String (.mq4 source)
        → tokio::fs::write(MT4/Experts/{trader}_{methodology}_{season}.mq4)
        → repository::strategy::insert(strategy_row)
    → emit("ea-generation-progress", { completed, total })
    ↓
Returns Vec<StrategyId> to frontend
Frontend updates Zustand: "X EAs ready in MT4/Experts/"

[USER MANUAL STEP: opens MT4 Strategy Tester, runs each EA on 10y tick data,
 saves each .htm report to a designated input folder]

User clicks "Ingest Reports from Season 7 Folder"
    ↓
Frontend: invoke("ingest_directory", { path, seasonId })
    ↓
commands/ingest.rs::ingest_directory
    ↓
ingest_service::ingest_directory(path, season_id):
    → glob *.htm
    → for each file (parallel via tokio::task::JoinSet):
        → spawn_blocking: parse + score (CPU-heavy)
        → tx: insert backtest_run, trade_log rows, score row
        → emit("batch-progress", { completed, total })
    → emit("season-leaderboard-updated", { season_id })
    ↓
Frontend: Tauri event listener invalidates leaderboard query (TanStack Query)
    → leaderboard re-renders with new ranks
```

**Why this shape:**
- Generation and ingestion are split (with manual MT4 work in between) per v1 constraint.
- Parallelism via `JoinSet` keeps the UI responsive even when ingesting 50 reports.
- `spawn_blocking` for parsing prevents one bad 200MB report from stalling the event loop.
- Events update the leaderboard immediately; no manual refresh.

### Flow 2: Forward-Test Demo Loop

```
User clicks "Start Forward-Test for Season 7 Top 3"
    ↓
commands/forward_test.rs::start_forward_test
    ↓
forward_test_service::start(season_id):
    → ensure_demo(account)  ← MANDATORY GATE
    → for each top-3 strategy:
        → repository::forward_test_run::insert(...)
    → spawn long-running poller task (tokio::spawn)
    ↓
Poller (every N minutes, configurable):
    → glob {ft_statement_dir}/*.htm modified since last_check
    → for each new file:
        → parse via phalanx-mt4-parser (statement variant)
        → repository::ft_equity_tick::insert
        → emit("ft-tick", { strategy_id, equity, timestamp })
    ↓
Frontend FT Dashboard: Tauri event listener appends tick to chart store
    → chart updates without re-fetching full series
```

**Why this shape:**
- The poller is owned by the service, not the UI. UI starts/stops it via commands.
- Pulling new statements is a strict diff (mtime-based) so re-ingesting the same file is cheap.
- The `ensure_demo` gate runs before any state-changing FT operation.

### Flow 3: Methodology Editor Save

```
User edits YAML in Monaco editor in MethodologyEditor.tsx
    ↓
Frontend: invoke("validate_yaml", { yamlText })
    ↓
methodology_service::validate(yaml_text):
    → serde_yaml::from_str → Methodology struct
    → jsonschema::validate against frozen schema
    → return ValidationResult { ok, errors[] }
    ↓
Frontend shows inline errors. On valid:
    → invoke("save_methodology", { id, yamlText })
    ↓
methodology_service::save:
    → write to methodologies/{id}.v{n}.yaml
    → reload registry (replace Arc<RwLock<...>> contents)
    → emit("methodology-registry-updated", { id })
    ↓
Frontend: trader pool view, generator preview re-fetch
```

**Why this shape:**
- Schema validation runs in Rust (single source of truth), surfaced to UI via command response.
- File-write is the canonical action; the registry refresh is downstream.
- v1 is **explicit reload** (save triggers reload). True file-watcher hot-reload (notify crate) is a v1.5 add-on — kept simple to avoid race conditions during active generation.

### State Management on Frontend

```
┌──────────────────────────────────────────────────────┐
│                Zustand Stores                        │
│                                                      │
│  uiStore: { selectedTraderId, modalOpen, theme }     │
│  ftStore: { liveTicks: Map<StrategyId, Tick[]> }     │
│  batchStore: { inFlight, completed, total }          │
└──────────────────────────────────────────────────────┘
                        ▲
                        │ updates from Tauri events
                        │
┌──────────────────────────────────────────────────────┐
│           TanStack Query (server state)              │
│                                                      │
│  Keys: ["leaderboard", seasonId]                     │
│        ["trader", traderId]                          │
│        ["methodology", id]                           │
│        ["ft-dashboard", seasonId]                    │
│                                                      │
│  Invalidation triggered by Tauri event listeners     │
└──────────────────────────────────────────────────────┘
                        ▲
                        │ queryFn = invoke()
                        │
                  Rust commands
```

**Rationale:**
- **Zustand for UI state** — small, ergonomic, no boilerplate, no Redux Toolkit overhead for a single-user app.
- **TanStack Query for Rust query results** — gives caching, stale-while-revalidate, automatic refetch on event-triggered invalidation. Replaces hand-rolled fetch + loading + error state in every component.
- Live data (FT ticks, batch progress) goes to Zustand because it streams; query data stays in TanStack Query because it's fetched on demand.

---

## Suggested Build Order (vertical slices, not horizontal layers)

This is the architectural ordering. The roadmap should map phases 1:1 onto these slices.

### Foundation (Phase 0)
- Tauri 2 scaffold with React/Vite + TypeScript + tauri-specta wired
- Cargo workspace with `phalanx-domain` crate (shared types only)
- SQLite via sqlx with **timestamped migrations** + UUID PKs + soft-delete columns
- `methodologies/_schema.json` frozen + 1 sample YAML loaded at startup
- Disclaimer gate (first-run modal blocking app entry)
- Logging (tracing) writing to `%APPDATA%/Phalanx/logs/`
- Config loader (Figment: TOML + env override)
- **No business logic yet.** Verify Rust↔React typed IPC works with one trivial `ping()` command.

### Vertical 1 — Single Report End-to-End (the keystone slice)
**Goal:** Drop one MT4 .htm into the app → see one row in the UI with score.
- `phalanx-mt4-parser` v0: parses 1 broker's report format with golden-file test
- `phalanx-scoring` v0: implements Log R² + Sharpe (others stubbed) with unit tests
- `phalanx-repository` v0: insert backtest_run + trade_log + score
- `ingest_service`: ties the above together with one transaction
- One UI route: "Ingest Report" button + simple table showing inserted runs
- **Acceptance:** parser handles 5+ broker fixtures (committed to repo) before this phase closes

### Vertical 2 — Methodology Registry + MQL4 Generator
**Goal:** Click "Generate EA" for one methodology + one trader → get compilable .mq4 file
- `phalanx-methodology` v1: schema validation, registry, startup load
- `phalanx-mql4-gen` v1: Tera templates for one strategy family (e.g., Donchian breakout)
- `generator_service`: render + write to `MT4/Experts/`
- One UI route: "Methodology Editor" (Monaco) + "Generate Single EA" button
- Methodology Editor uses `validate_yaml` command for inline schema feedback
- **Acceptance:** generated .mq4 compiles cleanly in MetaEditor (manual check) for 3+ methodologies

### Vertical 3 — Batch Orchestration + Leaderboard
**Goal:** Generate N EAs for a season, ingest N reports, see leaderboard sorted by composite score
- Extend scoring to full composite (Sortino + Calmar + Ulcer + monthly consistency)
- `ingest_service::ingest_directory` with parallel `JoinSet` + `batch-progress` events
- Leaderboard UI route with TanStack Query + event-triggered invalidation
- Trader pool generation (procedural — 50 traders for now)
- **Acceptance:** ingest 20 reports in under 30s on dev hardware

### Vertical 4 — Tournament Engine
**Goal:** Run a full season — submission gates, IS/OOS validation, top-3 selection, season transition
- `phalanx-tournament` v1: state machine, submission gates, OOS-degradation penalty
- Lab vs Tournament mode flag (Lab is permissive, Tournament enforces IS+OOS)
- Season management UI (start, view, advance)
- **Acceptance:** one full season runs end-to-end with promotion of top-3 to "Forward-Test Eligible"

### Vertical 5 — Forward-Test Dashboard
**Goal:** Top-3 strategies tracked live on demo broker, equity curves update via push events
- `forward_test_service`: poller, demo-only gate, statement ingestion
- FT Dashboard UI with live equity charts (Tauri event-driven)
- Settings: demo broker statement directory + poll interval
- **Acceptance:** poller picks up new daily statements within one poll interval and FT Dashboard reflects within seconds

### Vertical 6 — Hall of Fame + Procedural Trader Pool
**Goal:** Port HoF screen from prototype, generate hundreds of personas
- HoF UI with 6 inspired-by personas (citations preserved from prototype)
- Replace synthetic curves with real backtest curves once each persona has runs
- Procedural trader pool generator: hundreds of named personas with archetype-aligned methodology assignments
- **Acceptance:** HoF page shows real backtest equity for each persona; trader pool spawns 200+ traders with sensible methodology distributions

### Vertical 7 — Polish + Brand Lock + Compliance Pass
- Phalanx visual identity port (serif-italic, gold accents, dark palette, logo)
- Disclaimer copy reviewed by Compliance role
- Demo-only enforcement audit (every FT entry point grep'd)
- Performance: equity chart with 10k+ points must render in <500ms (uPlot canvas)
- Final QA + Security + Compliance sign-off (per non-negotiable standards)

**Why this order — dependency-driven, not prettiness-driven:**
- Parser before everything (no scores without parsed data)
- Scoring before generator (you must be able to score one report before generating many)
- Generator before batch orchestration (you must generate one EA before generating fifty)
- Tournament engine before forward-test (FT promotes from tournament results)
- HoF + procedural pool last because it's largely a UI/data-volume problem, not a logic problem

---

## Key Architectural Decisions (surface for user confirmation)

These are the decisions that the **/gsd:plan-phase** workflow needs explicit confirmation on before Phase 0 begins. Each is opinionated; alternatives exist; pick one and commit.

### Decision 1: Async Tokio Throughout
**Recommendation:** All Tauri commands `async`. CPU-heavy work via `spawn_blocking`. **Confidence: HIGH.**
**Why:** Tauri runs on tokio anyway. Sync commands block the runtime; on a desktop app for a single user this might be tolerable, but the moment you ingest 50 reports in parallel it's not. `spawn_blocking` is the explicit escape hatch.
**Alternative considered:** sync commands — rejected because batch ingest is core.

### Decision 2: sqlx with Timestamped File-Based Migrations
**Recommendation:** **sqlx + sqlx::migrate!() with files in `src-tauri/migrations/`. Confidence: HIGH.**
**Why:** sqlx is the de-facto standard, async-native, compile-time query verification (using `sqlx::query!`). Migrations are timestamped SQL files — git-friendly, rebase-friendly.
**Alternatives considered:**
- `rusqlite` + `rusqlite_migration`: rusqlite is sync, would force `spawn_blocking` on every query. Rejected.
- Handcrafted migration runner: reinventing a solved problem. Rejected.
- `sea-orm`: heavier ORM layer; Phalanx schema is small and stable enough that hand-written sqlx queries are clearer. Rejected.
**Note:** Use **sqlx offline mode** (`SQLX_OFFLINE=true` + committed `.sqlx/` cache) so CI/release builds don't need a live DB.

### Decision 3: Methodology Registry — Startup-Only Load in v1, Explicit Reload on Save
**Recommendation:** **Load YAML at startup. On `save_methodology`, explicitly rebuild registry. No file watcher in v1.** Confidence: HIGH.
**Why:** A `notify` crate file watcher introduces race conditions during active generator runs (registry mutates mid-batch). Explicit reload is one extra click but eliminates an entire class of bugs.
**Alternative considered:** notify-based hot-reload — defer to v1.5 once edge cases are mapped.

### Decision 4: MQL4 Template Engine — Tera
**Recommendation:** **Tera. Confidence: HIGH.**
**Why:** Mature, maintained by Vincent Prouillet, Jinja2-like syntax, conditionals + loops + macros + filters — all needed for non-trivial MQL4 generation (e.g., session filters, multi-timeframe entry conditions). Errors are clear and line-numbered.
**Alternatives considered:**
- **Handlebars**: weaker logic (no inline conditionals), would force pre-computed context bloat in Rust. Rejected.
- **Askama**: compile-time templates; great for type safety but means adding a methodology requires recompiling. **Disqualifying** — methodology editor must work without recompile.
- **Raw `format!` / string concat**: unmaintainable past 3 strategy families. Rejected.

### Decision 5: Frontend State — Zustand + TanStack Query
**Recommendation:** **Zustand for UI/live state, TanStack Query for command results. Confidence: HIGH.**
**Why:** Single-user desktop app. Redux Toolkit's structure is overhead without payoff. Zustand is 1KB, no providers, no boilerplate. TanStack Query handles caching/invalidation that you'd otherwise hand-roll.
**Alternative considered:** Redux Toolkit + RTK Query — rejected as oversized for the scale.

### Decision 6: Charting — uPlot for Equity Curves, Recharts for Aggregates
**Recommendation:** **uPlot (or `uplot-react` wrapper) for equity curves; Recharts for bar/distribution charts. Confidence: MEDIUM-HIGH.**
**Why:** 10-year equity curves with 1000s of trades = 1000s+ data points. uPlot uses canvas, renders 100k points in <50ms. Recharts is SVG-based — fine for small-data charts (monthly bars, score breakdowns) where animation/interactivity matters more than point count.
**Alternative considered:**
- **Apache ECharts**: capable but ~1MB bundle; uPlot is ~40KB. Rejected on bundle.
- **Lightweight Charts (TradingView)**: excellent for OHLC but overkill if you mostly want equity lines. Acceptable alternative if you find uPlot styling too sparse.
- **D3.js direct**: maximum control, maximum effort. Rejected — Phalanx isn't a charting product.

### Decision 7: Push (Tauri Events) for Live Data, Pull (Commands) for Snapshots
**Recommendation:** **Events for backtest progress / FT ticks / leaderboard delta. Commands for everything else. Confidence: HIGH.**
**Why:** Polling on a desktop app is wasted CPU/battery. Tauri events are first-class and cheap.
**Implementation note:** Use `tauri-specta` for typed event payloads to avoid stringly-typed event names.

### Decision 8: Logging — tracing crate, file appender in `%APPDATA%/Phalanx/logs/`
**Recommendation:** **`tracing` + `tracing-subscriber` + `tracing-appender` daily-rotating file. Confidence: HIGH.**
**Why:** Structured logging, async-aware, integrates with sentry/honeycomb later if needed. File location follows OS conventions (`AppData/Roaming/Phalanx/logs/` on Windows).
**Levels:** INFO default; DEBUG via env override; ERROR for any demo-only-violation attempt or parser failure.

### Decision 9: Error Model — `thiserror` in Libraries, `anyhow` Forbidden in Domain Crates
**Recommendation:**
- **Domain crates**: `thiserror`-derived enums (`ParseError`, `ScoringError`, `GeneratorError`, `MethodologyError`).
- **Service layer**: `AppError` enum that wraps domain errors + repository + I/O.
- **Commands**: `Result<T, AppError>` where `AppError: Serialize` so the frontend gets typed errors.
- **`anyhow`**: only in `main.rs` startup or one-off CLI tools. Forbidden in libraries.
**Confidence: HIGH.**
**Why:** Frontend needs to discriminate "parser failed" vs "DB locked" vs "demo gate violated" to render appropriate UI. `anyhow::Error` collapses all that into a string.

### Decision 10: Configuration — Single TOML at `config/phalanx.toml`, Env Overrides via Figment
**Recommendation:** **One `phalanx.toml` for app-level config (MT4 paths, scoring weights, poll intervals, log level). Per-environment override via `PHALANX__` env vars. Confidence: HIGH.**
**Why:** TOML is the Rust standard, Figment merges layers cleanly. Scoring weights in config = tunable without recompile. MT4 paths must be user-editable (settings UI).
**What goes in DB vs config:** static knobs → config; per-trader/per-season data → DB.

### Decision 11: tauri-specta vs taurpc
**Recommendation:** **tauri-specta. Confidence: MEDIUM-HIGH.** (verify against Context7 in Phase 0)
**Why:** Generates TypeScript types from Rust command signatures + event payloads. Mature, widely adopted in Tauri 2 projects. taurpc adds an RPC abstraction that's nice but more opinionated.
**Action:** Verify current Tauri 2 compatibility in Phase 0 before locking. If tauri-specta has a regression, taurpc is the fallback.

### Decision 12: Tauri Filesystem Allowlist — Scoped, Not Open
**Recommendation:** **`tauri.conf.json` allowlist scoped to MT4 folder, methodologies/, config/, app data dir. Confidence: HIGH.**
**Why:** Tauri 2's capability system requires explicit FS scopes. Open allowlists are a security smell. Scope each command to the directories it needs.
**Action:** First-run flow asks user for MT4 path + demo statement dir; both written to config and added to runtime FS scope (Tauri 2 supports dynamic scope extension).

---

## Scaling Considerations (single-user desktop reality check)

Phalanx is single-user local. There is no "millions of users" axis. The scaling axes are **data volume per user** and **batch operation throughput**.

| Scale Axis | At baseline | At year 1 | At year 5 |
|------------|-------------|-----------|-----------|
| Backtest reports | 50 | 5,000 | 50,000 |
| Trade rows | 50k | 5M | 50M |
| FT equity ticks | 10k | 1M | 10M |
| Methodologies | 10 | 50 | 200 |

### Scaling Priorities

1. **First bottleneck — SQLite write throughput on batch ingest.**
   **Fix:** Enable WAL mode + `synchronous=NORMAL` + bulk inserts in single transaction. Already standard practice; worth the 10-line setup in `repository::init()`.
2. **Second bottleneck — equity chart rendering on 50M+ trade history.**
   **Fix:** Chart at the score level (one point per backtest run), not the trade level. Trade-level view is filtered to single-strategy detail page where a single backtest is rendered (capped at ~50k points by the report itself).
3. **Third bottleneck — startup time loading hundreds of YAML methodologies.**
   **Fix:** Defer (likely a non-issue at <500 methodologies). If hit: parallel `tokio::fs::read` + parse via `JoinSet`.
4. **Non-bottleneck — concurrent users.** Single-user app; no contention. Don't design for it.

---

## Anti-Patterns

### Anti-Pattern 1: Horizontal Layer Build Order
**What people do:** "Let me build the entire parser first, then the entire scoring engine, then the entire generator, then start on UI."
**Why it's wrong:** Six months of work before any user feedback or integration validation. Layer assumptions don't meet reality until it's too late to refactor cheaply. Bug surface is enormous when finally integrated.
**Do this instead:** Vertical slices. One report → one score → one row in UI in week 1. Then add the second strategy family, then batch.

### Anti-Pattern 2: Business Logic in Tauri Commands
**What people do:** Stuff parsing + scoring + DB writes + event emission directly into the `#[tauri::command]` function.
**Why it's wrong:** Untestable without spinning up Tauri. Untraceable when one command does five things. Commands grow into 200-line monsters.
**Do this instead:** Commands are 5-15 lines: deserialize → call service → return. All logic in services (testable with `AppState` test harness) or domain crates (testable with strings).

### Anti-Pattern 3: I/O in Domain Crates
**What people do:** Parser opens the file itself; scorer queries the DB for trades.
**Why it's wrong:** Couples pure logic to async runtime + filesystem + DB. Tests need fixtures; refactors cascade.
**Do this instead:** Domain crates accept inputs as values, return outputs as values. Service layer does I/O.

### Anti-Pattern 4: Untyped Tauri Commands / Events
**What people do:** `invoke<any>("do_thing", { stuff: "..." })` and `listen("event-x", e => ...)` with no types.
**Why it's wrong:** Renames break silently. Refactors require grep. Onboarding is painful.
**Do this instead:** **tauri-specta** generates TS bindings from Rust signatures. Frontend imports `commands.doThing(...)` typed end-to-end. Same for events.

### Anti-Pattern 5: Methodology Schema Evolution Without Versioning
**What people do:** Edit `_schema.json` whenever a new field is needed; existing YAML breaks silently.
**Why it's wrong:** Existing methodologies stop loading; runs become non-reproducible.
**Do this instead:** `schema_version` on every YAML file. Loader supports N and N-1; YAML files migrated explicitly with a `phalanx migrate-methodologies` command for major bumps. **Freeze v1 schema before Vertical 2.**

### Anti-Pattern 6: Polling Where Push Would Work
**What people do:** Frontend polls `get_batch_progress` every 500ms during ingest.
**Why it's wrong:** Wasted CPU, lag between actual progress and UI update, race conditions on completion.
**Do this instead:** Service emits `batch-progress` events as work completes; frontend listens once.

### Anti-Pattern 7: Optimistic UI on Methodology Edits
**What people do:** Frontend marks a methodology saved before Rust validates and writes.
**Why it's wrong:** Schema validation must run on the Rust side. Optimistic UI hides real validation errors.
**Do this instead:** Validate first via command, render inline errors, then save. No optimistic UI on schema-bearing edits.

### Anti-Pattern 8: Live Account "Just Once for Testing"
**What people do:** Bypass the demo gate temporarily for a "quick test."
**Why it's wrong:** This is exactly how compliance violations happen. There is no "temporary."
**Do this instead:** Demo gate is the only path. Test against a demo account flagged Demo. The gate has zero override flag in v1.

### Anti-Pattern 9: SQLite Schema Without UUIDs and Timestamps
**What people do:** Auto-increment integer PKs, no created_at/updated_at, "we'll add them when we need sync."
**Why it's wrong:** v2 sync engine becomes a rewrite. Auto-increment IDs collide on merge; missing timestamps mean no conflict resolution.
**Do this instead:** **From migration 0001:** UUID v4 PKs (`TEXT NOT NULL`), `created_at`/`updated_at`/`deleted_at` (`TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))` for timestamps; nullable for soft-delete). Already in PROJECT.md constraints — enforce in migration linter.

---

## Integration Points

### External Systems

| System | Integration Pattern | Notes |
|--------|---------------------|-------|
| **MT4 (Strategy Tester)** | File-based: write `.mq4` to `MT4/Experts/`, user runs tests, drops `.htm` to ingest dir | No DLL bridge in v1; manual workflow. Scope FS allowlist tightly. |
| **MT4 (demo broker statements)** | Polling: scan demo statement directory for new `.htm` files | Default poll interval: 5 minutes (configurable). Use mtime diff to skip unchanged files. |
| **Filesystem (methodologies dir)** | YAML read at startup + on save | Dir lives at repo root for git-tracking. v1 = explicit reload on save. |
| **Filesystem (config dir)** | TOML read at startup | Figment loader; env var overrides. |

### Internal Boundaries

| Boundary | Communication | Contract |
|----------|---------------|----------|
| Frontend ↔ Rust commands | Tauri IPC (typed via tauri-specta) | Generated `bindings.ts`; commands return `Result<T, AppError>` |
| Frontend ↔ Rust events | Tauri event bus (typed payloads) | Stable event names + versioned payloads |
| Service ↔ Repository | sqlx async functions, transactions passed in | Each service method begins/commits its transaction |
| Service ↔ Domain crates | Plain function calls, pure data | No async, no I/O — just `(Input) -> Result<Output, DomainError>` |
| Generator ↔ Methodology Registry | Read-only access to `Arc<RwLock<Registry>>` | Registry is rebuilt atomically on save; reader holds RwLock briefly |
| Forward-Test Service ↔ Demo Account | Demo-only gate at every entry point | Wraps every state-mutating FT op |

---

## Cross-Cutting Concerns

### Logging
- Crate: `tracing` + `tracing-subscriber` + `tracing-appender`
- Location: `%APPDATA%/Phalanx/logs/` on Windows; `~/Library/Logs/Phalanx/` on macOS; `~/.local/share/phalanx/logs/` on Linux (use `directories` crate to resolve)
- Format: JSON for log files, pretty for stdout in dev
- Rotation: daily, retain 14 days
- Span instrumentation on every service method (`#[tracing::instrument]`)

### Error Model
- Domain crates: `thiserror` enums per crate (`ParseError`, `ScoringError`, etc.)
- Service layer: `AppError` enum wrapping domain errors + sqlx + io::Error
- Commands return `Result<T, AppError>` — `AppError` derives `Serialize` so frontend gets discriminated unions
- `anyhow` permitted only in `main.rs` startup paths
- All errors logged at `tracing::error!` with full context before bubbling

### Configuration
**Single source:** `config/phalanx.toml`
```toml
[paths]
mt4_experts_dir = "C:/Program Files (x86)/MetaTrader 4/MQL4/Experts"
mt4_report_inbox = "C:/Users/.../Phalanx/inbox"
ft_statement_dir = "C:/Users/.../FT Statements"

[scoring.weights]
log_r2 = 0.30
sharpe = 0.15
sortino = 0.15
calmar = 0.15
ulcer = 0.15
monthly_consistency = 0.10

[forward_test]
poll_interval_secs = 300
demo_only = true   # CANNOT be set to false in v1

[logging]
level = "info"
```
- Loaded at startup via Figment
- Env var overrides: `PHALANX__SCORING__WEIGHTS__LOG_R2=0.4`
- Settings UI updates this file via `save_config` command (validated on load)

### Disclaimers and Demo-Only Enforcement
- **First-run gate:** modal blocks app entry until "I understand this is not financial advice and v1 supports demo accounts only" is acknowledged. Acknowledgement persisted in DB (`app_settings` table) with timestamp.
- **Forward-test entry gate:** every FT command calls `ensure_demo(account)` before any state change. Failure logs at `ERROR` and returns `AppError::DemoOnly`.
- **Config-level lock:** `forward_test.demo_only = true` is enforced in code as a compile-time invariant in v1 (the value is read but ignored — the function literally does not have a code path for live).
- **UI affordance:** every FT screen displays a persistent "DEMO ONLY" badge in the Phalanx gold accent.

---

## Sources

- **Tauri 2 architecture & IPC patterns** — Tauri official docs (https://v2.tauri.app/develop/) — HIGH confidence (verify in Phase 0 with Context7 for any version-specific APIs)
- **tauri-specta** — https://github.com/specta-rs/tauri-specta — typed IPC + event bindings, MEDIUM-HIGH (verify current Tauri 2 compatibility before locking in Phase 0)
- **sqlx + migrations** — https://github.com/launchbadge/sqlx — HIGH; sqlx::migrate! macro is the canonical approach
- **Tera template engine** — https://keats.github.io/tera/docs/ — HIGH; mature, Jinja2-style, suited for code generation
- **uPlot performance** — https://github.com/leeoniya/uPlot — HIGH; canvas-based, sub-millisecond renders for 100k points
- **Zustand** — https://github.com/pmndrs/zustand — HIGH; canonical lightweight React state
- **TanStack Query** — https://tanstack.com/query — HIGH; canonical async server-state
- **tracing crate** — https://docs.rs/tracing — HIGH; structured logging Rust standard
- **thiserror + anyhow** — https://github.com/dtolnay/thiserror, https://github.com/dtolnay/anyhow — HIGH; library/app error model standard
- **Figment** — https://github.com/SergioBenitez/Figment — HIGH; layered config loader
- **Phalanx PROJECT.md** — local; HIGH; constraints + key decisions inform every architectural choice above

**Verification flagged for Phase 0:**
- tauri-specta API stability for Tauri 2 (`mcp__context7__resolve-library-id` + query)
- sqlx + Tauri 2 plugin compatibility (vs `tauri-plugin-sql` direct usage)
- Tauri 2 dynamic FS scope extension API surface (for first-run MT4 path config)

---

*Architecture research for: Phalanx — local-first Tauri tournament engine for MT4 strategies*
*Researched: 2026-04-19*
