# Phase 2: Methodology Registry + Tournament Scoring + WFO — Research

**Researched:** 2026-04-19
**Domain:** Tournament-grade quantitative strategy scoring + walk-forward optimisation + schema-driven registry/editor + season state machine
**Confidence:** HIGH (algorithms, formulae, structural-risk heuristics, season state-machine pattern); MEDIUM (Monaco schema-driven autocomplete in Tauri 2 webview, Lightweight-Charts breakdown bar layout)

## Summary

Phase 2 is the architectural keystone — every downstream phase consumes one of the three subsystems built here. The methodology JSON Schema is already FROZEN (Plan 00-03 / METHOD-00) at `schema_version: 1`; Phase 2 builds the **registry crate's editor + reload-on-save flow** on top of that frozen contract, **expands the bundled library from 1 to 8 starter methodologies**, ships the **composite scoring engine** with structural-risk filter and WFO/OOS-degradation, ships the **tournament season state machine**, and surfaces all three through frontend routes (Methodology Editor + Tournament view + Score Breakdown panel). The structural-risk filter MUST run **before** scoring (not as a metric inside the composite) so martingale/grid strategies are *rejected* rather than *cosmetically penalised by a smooth-curve formula they game by design*. Walk-forward + OOS-degradation MUST ship in v1 because retrofitting either retroactively forces re-scoring of every historical leaderboard row.

Two non-trivial implementation challenges define the technical risk surface: **(a) structural-risk heuristics** are heuristic by definition (martingale = position size doubling on consecutive losses; grid = equally-spaced orders without SL; asymmetric payoff = avg-win < 0.3 × avg-loss with > 70% win rate) — they must be conservative-by-default to prevent gaming, but tunable via Figment so a Phase 4 fixture-driven calibration can refine without code change; and **(b) Monaco editor schema-driven autocomplete** in a Tauri 2 webview requires loading the schema as a static asset (the same `_schema.v1.json` Plan 00-03 froze) and registering it with `monaco.languages.yaml.yamlDefaults.setDiagnosticsOptions({ schemas: [...] })` via the `monaco-yaml` adapter — this is well-documented but requires the YAML language worker which is not bundled by default.

The dominant architectural decisions: **Tournament season state machine is event-sourced** (one row per `season_transitions`, current state derived by folding events) so the audit trail is the same data structure the state machine reads; **scoring is post-ingest, eager** (Phase 1's `commands.ingestReport` triggers a scoring task that writes to a new `scores` table keyed by `(backtest_run_id, formula_version)`) so the Lab leaderboard never blocks on a score computation; **structural-risk filter returns a typed `RiskFilterReport`** with reasons so the UI can show *why* a methodology was rejected rather than a generic "filtered out"; **walk-forward windows are stored as a denormalised `walk_forward_windows` JSON column** on `scores` so the per-window OOS positivity can be queried without recomputing.

**Primary recommendation:** Decompose Phase 2 into four parallel-where-possible plans — (1) Methodology registry crate expansion + 8 starter YAMLs (extends `phalanx-methodology`), (2) Scoring engine crate (extends `phalanx-scoring`) + new `scores` repository + scoring service, (3) Tournament engine crate (extends `phalanx-tournament`) + new `tournament_seasons` + `season_transitions` repository + season state machine + WFO runner, (4) Frontend routes (Methodology Editor + Tournament view + Score Breakdown panel + Leaderboard score column) composed on top of the three crates. Plans 1, 2, 3 can run in **parallel** (Wave 1) — they touch separate crate directories and separate migration files. Plan 4 runs in **Wave 2** — it depends on the typed IPC commands and bindings.ts shape from all three.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Methodology Registry:**
- Already started by Phase 0 — schema FROZEN at v1, sample YAML validates at startup. Phase 2 builds the FULL registry on top.
- Storage: YAML files in `phalanx/methodologies/` directory; Phase 0 ships 1 sample (Donchian breakout); Phase 2 expands to ≥8 starter methodologies (per METHOD-07: SMC order blocks, ICT Silver Bullet, Malaysian SNR MTF TL, Wyckoff, Donchian breakout, Bollinger MR, EMA-ribbon, harmonic patterns).
- Loading: `Arc<RwLock<MethodologyRegistry>>` held at startup; explicit reload on user save (no file watcher in v1 — race conditions per RESEARCH).
- In-app editor: Form mode (typed fields → schema-driven UI) + YAML mode (Monaco editor with schema-driven autocomplete). Both write to the same file; atomic `temp + rename` to avoid partial writes.
- Schema validation on every load: actionable errors point to file + line + offending field. The `phalanx-methodology` crate from Phase 0 already does this — Phase 2 wires it into the editor flow.

**Scoring Engine:**
- Pure-domain crate `phalanx-scoring` (already stubbed in Phase 0). Phase 2 fully populates.
- Composite formula: per SCORE-01 weights — Log R² 35% + Sharpe 15% + Sortino 10% + Calmar 10% + Ulcer Index 10% + monthly consistency 10% + tail-risk penalty 10%. Weights configurable via Figment (`ScoringWeights` struct exists with placeholder defaults).
- Tail-risk penalty (SCORE-02): `max_consecutive_losses × largest_dd_pct`; subtracted from raw composite.
- OOS-degradation penalty (SCORE-03): `final_score = IS_score × (1 - clamp(OOS_drop_ratio, 0, 0.5))`. Tournament mode only.
- Structural risk filter (SCORE-04): runs **BEFORE** scoring. Detects martingale-style position scaling, unbounded open-position growth, asymmetric payoff in wrong direction. Pass/Fail with reason. Tournament rejects on Fail; Lab logs warning + scores anyway.
- Minimum 200-trade gate (SCORE-05): below this, no Tournament eligibility.
- Scoring formula version locked per season (SCORE-06): version recorded with each score.
- Property-based tests (SCORE-07): proptest covering monotonicity, bounds, edge cases.
- Per-score breakdown UI (SCORE-08): show every component contribution + final composite + which structural-risk gates passed/failed.

**Tournament Engine:**
- Pure-domain crate `phalanx-tournament` (already stubbed in Phase 0).
- Season state machine (TOURN-01): Submissions → Backtesting → Judging → Top-3 Selection → Forward-Test → Settlement. Each transition is explicit; no auto-advance.
- Lab vs Tournament mode (TOURN-02): Lab accepts any backtest range, any trade count, any modelling quality. Tournament requires explicit IS+OOS split metadata + modelling quality ≥ floor + spread > 0 + ≥ 200 trades + structural risk filter pass.
- Locked symbol set per season (TOURN-04): defined in season config.
- Walk-forward window (TOURN-05): default 12mo train / 3mo test, stepped quarterly. Configurable per methodology family.
- Top-3 selection (TOURN-06): requires ≥70% positive OOS windows + highest composite score.
- Sensitivity check (TOURN-07): score must hold within tolerance under ±10% / ±20% parameter perturbation; failures flagged.
- Free-parameter cap (TOURN-08): methodologies with >5 free parameters need explicit override flag.
- Persistent season state (TOURN-09): SQLite tables for seasons + season transitions; UI shows current phase + next gate.
- Audit trail (TOURN-10): every score, every gate decision, every top-3 selection logged with timestamp + scoring formula version.

**Mode separation (load-bearing):**
- Lab: scoring engine runs but doesn't enforce gates. Score informational. No structural-risk filter blocking. No OOS-degradation penalty applied.
- Tournament: ALL gates enforced. Structural risk filter REJECTS martingale/grid before scoring. OOS-degradation penalty applied. Below-floor modelling quality REJECTED.

**UI surfaces in Phase 2:**
- Methodology Editor (METHOD-06): Form mode + YAML mode (Monaco); schema-driven autocomplete; reload-on-save.
- Score breakdown panel on every BacktestRunDetail.
- Tournament view with season state machine: phase indicator, gate decisions log, top-3 selection panel.
- Configuration view for scoring weights + tournament thresholds (Figment-backed).

### Claude's Discretion

- Exact UI design for methodology editor (Monaco vs custom; specific schema-driven autocomplete approach)
- Internal Rust module boundaries within `phalanx-scoring` (planner picks)
- Specific structural-risk filter heuristics (martingale detection threshold, grid detection algorithm — research informs below)
- Whether to compute scores eagerly on ingest or lazily on Tournament submission
- Tournament season UI route layout

### Deferred Ideas (OUT OF SCOPE)

- AI trader agents that author methodologies via Claude API (v2 — POOL/LIVE work)
- Cloud-sync of methodology library across machines (v2)
- Methodology marketplace / sharing (v2)
- Per-methodology version control (Phase 2 ships single version per methodology; v2 could add semver)
- Real-time score recomputation during backtest (currently post-ingest only)
- Backtest re-run with updated weights without re-ingesting (compute-from-stored is the right pattern; defer to Phase 2 plan-phase decision)
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| METHOD-01 | Versioned methodology definitions stored as YAML files in `methodologies/`, parsed via `serde_norway` | §2 (registry crate already loads via serde_norway from Plan 00-03; expand to glob-load all `*.v1.yaml`) |
| METHOD-02 | Frozen JSON Schema with `schema_version` field; deterministic forward-migration functions per version bump | Schema FROZEN at Phase 0; Plan 00-03 already shipped `migrate_to_current` with v=1 arm + `UnknownSchemaVersion` catch-all (§2.1) |
| METHOD-03 | Schema includes name, family, description, supported symbols, supported timeframes, parameters with defaults + ranges, MQL4 template fragment slot, public source citations | All fields already in `_schema.v1.json` from Plan 00-03 (verified) |
| METHOD-04 | Registry loaded into `Arc<RwLock<MethodologyRegistry>>` at startup; explicit reload on save | §2.2 (RwLock pattern; reload triggered by save command) |
| METHOD-05 | Schema validation on every load with actionable error messages pointing to file + line | `MethodologyError::SchemaViolation(Vec<String>)` already carries pre-formatted "at <json-pointer>: <reason>" strings (§2.1, Plan 00-03) |
| METHOD-06 | In-app methodology editor with Form mode (typed fields) and YAML mode (Monaco editor) — both write to same file | §2.4 (Monaco + monaco-yaml + schema URI registration; Form derived from JSON Schema) |
| METHOD-07 | Bundled starter library with at least 8 methodologies (SMC order blocks, ICT Silver Bullet, Malaysian SNR MTF TL, Wyckoff, Donchian breakout, Bollinger MR, EMA-ribbon, harmonic patterns) | §2.6 (template-fragment slot is a 1:1 .tera filename; Phase 3 fills MQL4 bodies; Phase 2 ships YAML metadata + placeholder .tera files matching Plan 00-03's pattern) |
| SCORE-01 | Composite score: Log R² 35% + Sharpe 15% + Sortino 10% + Calmar 10% + Ulcer 10% + monthly consistency 10% + tail-risk penalty 10% | §3.1-3.7 (algorithms + closed-form formulae; weights from Figment with locked defaults) |
| SCORE-02 | Tail-risk penalty = `max_consecutive_losses × largest_dd_pct`; subtracted from raw composite | §3.8 (definition; subtraction step in compose pipeline) |
| SCORE-03 | OOS-degradation penalty in Tournament mode: `final_score = IS_score × (1 - clamp(OOS_drop_ratio, 0, 0.5))` | §3.9 (closed-form; clamp prevents adversarial OOS_drop_ratio sign flip) |
| SCORE-04 | Structural risk filter runs **before** scoring — rejects martingale, unbounded open-position growth, asymmetric payoff in wrong direction | §4 (heuristics + thresholds + defense-in-depth multi-test) |
| SCORE-05 | Minimum 200-trade gate before Tournament leaderboard | Single counter check; baked into `enforce_tournament_gates` |
| SCORE-06 | Scoring formula version locked per tournament season; recorded with each score | §3.10 (`SCORING_FORMULA_VERSION: u32 = 1` + `formula_version` column on `scores` table) |
| SCORE-07 | Pure crate with property-based tests (proptest) and snapshot tests (insta) on fixed equity-curve fixtures | §3.11 (proptest invariants + insta snapshots) |
| SCORE-08 | Per-score breakdown UI showing each component contribution + final composite | §6.3 (Recharts horizontal bar chart on BacktestRunDetail) |
| TOURN-01 | Season state machine: Submissions → Backtesting → Judging → Top-3 Selection → Forward-Test → Settlement | §5.1 (state machine with explicit transition fns; event-sourced) |
| TOURN-02 | Lab mode any range; Tournament mode requires IS+OOS split metadata | §5.2 (`SubmissionMode { Lab, Tournament { is_window, oos_window } }`) |
| TOURN-03 | Tournament mode rejects on missing IS/OOS split, modelling quality below floor, spread = 0, < 200 trades | §5.3 (`enforce_tournament_gates` is a single fn returning `Result<(), GateRejection>`) |
| TOURN-04 | Locked symbol set per season | §5.4 (`SeasonConfig.locked_symbols: Vec<String>`) |
| TOURN-05 | Walk-forward window configurable per methodology family (default 12mo train / 3mo test, stepped quarterly) | §5.5 (rolling-window stepper; per-family overrides via methodology metadata) |
| TOURN-06 | Top-3 selection: ≥70% positive OOS windows AND highest composite score | §5.6 (selection algorithm) |
| TOURN-07 | Sensitivity check: score must hold within tolerance under ±10% / ±20% parameter perturbation | §5.7 (perturbation harness) |
| TOURN-08 | Methodologies with >5 free parameters require explicit override flag | §5.8 (count + check at submission gate) |
| TOURN-09 | Season transitions update STATE persistently; UI shows current phase + next gate | §5.1 (event-sourced; current state derived by fold) + §6.4 (UI) |
| TOURN-10 | Audit trail — every score, every gate decision, every top-3 selection logged | §5.9 (`audit_log` table; one row per event with timestamp + formula_version) |

</phase_requirements>

## Standard Stack

### Core (already in workspace; no new workspace deps for Plans 1-3)
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| serde, serde_json, serde_norway | 1, 1, 0.9 | YAML/JSON serialisation | Workspace deps; methodology crate already uses |
| jsonschema | 0.18 (`draft202012`) | Schema validation | Plan 00-03 frozen contract |
| sqlx | 0.8 (sqlite/tokio) | Database access | Workspace dep; same single-pool pattern as Plan 01-02 |
| chrono | 0.4 (serde) | Time handling | Workspace dep; used by domain types + season state machine |
| rust_decimal | 1.36 (serde-str) | Precision math | Workspace dep; scoring math uses Decimal for money + f64 for ratios |
| thiserror | 1 | Error enums | Workspace dep |
| tracing | 0.1 | Structured logging | Workspace dep; log every gate decision |
| tauri-specta | 2.0.0-rc.24 | Typed IPC | Already mounted in `lib.rs::build_specta_builder()` |
| Tera | 1 | Template loading | Already in workspace; Phase 2 reads template *names* only — Phase 3 renders |

### Supporting (per-crate dev-deps)
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| proptest | 1.5 | Property-based tests | `phalanx-scoring` (already declared); add to `phalanx-tournament` for state-machine invariants |
| insta | 1.40 (`redactions`) | Snapshot tests | `phalanx-scoring` for fixed equity-curve scoring snapshots; pattern from Plan 01-01 |
| pretty_assertions | 1 | Diff-friendly test failures | `phalanx-tournament` for state-machine event diffs |

### Frontend deps (Plan 4 only — added to `package.json`)
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `monaco-editor` | ^0.52 | YAML editor with autocomplete | Industry standard; already used by VS Code; Tauri 2 webview compatibility verified (loads as web worker) |
| `monaco-yaml` | ^5.2 | YAML language service for Monaco | Adds JSON Schema-driven autocomplete + diagnostics inside Monaco YAML files |
| `@monaco-editor/react` | ^4.6 | React wrapper for Monaco | Saves ~150 lines of imperative Monaco lifecycle plumbing; tree-shakes the unused languages |
| (existing) `recharts` | already a transitive dep we'll lift to direct | Per-score breakdown horizontal bar chart | RESEARCH §6.3 (PROJECT brief locks Recharts for leaderboard sparklines + bars; same lib for breakdown) |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Monaco + monaco-yaml | CodeMirror 6 + @codemirror/lang-yaml + @codemirror/json-schema | CodeMirror is lighter (~80KB vs Monaco's ~500KB) but Monaco's schema-driven autocomplete is the industry default and matches the user's existing Monaco mental model from VS Code. **Decision: Monaco** — Phase 2 budget allows the bundle delta; the UX win is significant for a power-user editor. |
| Event-sourced season state | Current-state column updated on each transition | Event-sourced gives audit trail for free (TOURN-10) and lets us replay any season's history. Current-state is simpler but TOURN-10 forces audit anyway. **Decision: event-sourced** — audit + state derive from same table. |
| Eager scoring on ingest | Lazy scoring on Tournament submission | Eager makes the Lab leaderboard show scores immediately (better UX); lazy avoids scoring runs that never enter Tournament. **Decision: eager** — 200-trade gate filters most noise; scoring is < 100ms per backtest of typical size. |
| `walk_forward_windows` as separate table | Denormalised JSON column on `scores` | Separate table allows per-window queries (e.g. "average OOS positivity per quarter across all backtests"). JSON column is simpler. **Decision: JSON column** — Phase 2 doesn't need cross-window queries; Phase 4 can normalise if needed. |

**Installation (Plan 4 only):**
```bash
pnpm add monaco-editor monaco-yaml @monaco-editor/react
# recharts is already pulled transitively; lift to direct dep:
pnpm add recharts
```

## Architecture Patterns

### Recommended Project Structure (additions to existing tree)
```
phalanx/
├── methodologies/                         # +7 new YAML files
│   ├── _schema.v1.json                    # FROZEN — DO NOT TOUCH
│   ├── donchian-breakout-baseline.v1.yaml # already shipped
│   ├── smc-order-blocks.v1.yaml           # NEW
│   ├── ict-silver-bullet.v1.yaml          # NEW
│   ├── malaysian-snr-mtf-tl.v1.yaml       # NEW
│   ├── wyckoff-spring-upthrust.v1.yaml    # NEW
│   ├── bollinger-mean-reversion.v1.yaml   # NEW
│   ├── ema-ribbon-trend.v1.yaml           # NEW
│   └── harmonic-bat-pattern.v1.yaml       # NEW
├── templates/mql4/                        # +7 placeholder .tera (Phase 3 fills bodies)
│   └── (matching .v1.tera files)
├── src-tauri/
│   ├── crates/
│   │   ├── phalanx-methodology/           # EXTENDED
│   │   │   └── src/
│   │   │       ├── registry.rs            # NEW — Arc<RwLock<MethodologyRegistry>>
│   │   │       └── editor.rs              # NEW — save() with atomic temp+rename
│   │   ├── phalanx-scoring/               # FILLED OUT
│   │   │   └── src/
│   │   │       ├── lib.rs                 # re-exports
│   │   │       ├── metrics.rs             # log_r2, sharpe, sortino, calmar, ulcer, monthly
│   │   │       ├── tail_risk.rs           # max_consecutive_losses, penalty
│   │   │       ├── structural_risk.rs     # martingale + grid + asymmetric_payoff filters
│   │   │       ├── compose.rs             # weighted compose + OOS degradation
│   │   │       ├── breakdown.rs           # ScoreBreakdown struct (UI-facing)
│   │   │       └── version.rs             # SCORING_FORMULA_VERSION = 1 const
│   │   ├── phalanx-tournament/            # FILLED OUT
│   │   │   └── src/
│   │   │       ├── lib.rs                 # re-exports
│   │   │       ├── season.rs              # SeasonPhase enum + transition functions
│   │   │       ├── gate.rs                # enforce_tournament_gates(submission, methodology)
│   │   │       ├── walk_forward.rs        # WfoStepper + WfoWindow + run_windows()
│   │   │       ├── selection.rs           # top-3 selection algorithm
│   │   │       ├── sensitivity.rs         # parameter perturbation harness
│   │   │       └── audit.rs               # AuditEvent struct + helpers
│   │   └── phalanx-repository/            # +3 new modules
│   │       └── src/
│   │           ├── scores.rs              # NEW
│   │           ├── tournament_seasons.rs  # NEW
│   │           ├── season_transitions.rs  # NEW (event log)
│   │           └── audit_log.rs           # NEW
│   ├── migrations/
│   │   └── 20260420030000_scoring_and_tournament.sql  # NEW
│   └── src/
│       ├── commands/
│       │   ├── methodology.rs             # NEW — list/get/save/validate
│       │   ├── scoring.rs                 # NEW — get_score_breakdown
│       │   └── tournament.rs              # NEW — list/create/advance season
│       └── services/
│           ├── methodology.rs             # NEW — orchestrates registry reload
│           ├── scoring.rs                 # NEW — eager scoring on ingest hook
│           └── tournament.rs              # NEW — orchestrates state transitions
└── src/                                   # Frontend
    ├── methodology/                       # NEW route module
    │   ├── MethodologyView.tsx
    │   ├── MethodologyEditor.tsx
    │   ├── FormMode.tsx
    │   ├── YamlMode.tsx                   # wraps Monaco
    │   ├── monacoSetup.ts                 # registers monaco-yaml schema
    │   ├── useMethodologies.ts
    │   ├── useSaveMethodology.ts
    │   └── __tests__/
    ├── tournament/                        # NEW route module
    │   ├── TournamentView.tsx
    │   ├── SeasonStateMachine.tsx
    │   ├── PhaseIndicator.tsx
    │   ├── GateDecisionsLog.tsx
    │   ├── Top3SelectionPanel.tsx
    │   ├── useSeasons.ts
    │   ├── useAdvanceSeason.ts
    │   └── __tests__/
    └── lab/                               # EXTENDED
        ├── ScoreBreakdownPanel.tsx        # NEW — embedded into ReportDetail
        └── __tests__/ScoreBreakdownPanel.test.tsx
```

### Pattern 1: Pure-Crate / Service / Command Layering
**What:** All business logic lives in pure-domain crates (`phalanx-scoring`, `phalanx-tournament`, `phalanx-methodology`). I/O lives in `services/`. Tauri command wrappers (5-15 lines) live in `commands/`.
**When to use:** Every Phase 2 subsystem.
**Example:** `phalanx-scoring::compose::compose_score(metrics, weights, mode)` is pure; `services::scoring::score_run(state, run_id)` reads from db, calls compose, writes to db, emits Tauri event.

### Pattern 2: Event-Sourced Season State Machine
**What:** Current state derived by folding `season_transitions` rows. Each transition records `from_phase`, `to_phase`, `triggered_at`, `triggered_by`, `notes`, `formula_version`.
**When to use:** TOURN-01 + TOURN-09 + TOURN-10 (state machine + persistence + audit) — collapses three REQs into one mechanism.
**Example:**
```rust
pub fn current_phase(transitions: &[SeasonTransition]) -> SeasonPhase {
    transitions.last().map(|t| t.to_phase).unwrap_or(SeasonPhase::Submissions)
}

pub fn advance(current: SeasonPhase, intent: AdvanceIntent) -> Result<SeasonPhase, AdvanceError> {
    use SeasonPhase::*;
    match (current, intent) {
        (Submissions, AdvanceIntent::CloseSubmissions) => Ok(Backtesting),
        (Backtesting, AdvanceIntent::FinishBacktests) => Ok(Judging),
        (Judging, AdvanceIntent::SelectTop3) => Ok(Top3Selection),
        (Top3Selection, AdvanceIntent::AttachForwardTest) => Ok(ForwardTest),
        (ForwardTest, AdvanceIntent::Settle) => Ok(Settlement),
        // any other pair = invalid transition
        _ => Err(AdvanceError::InvalidTransition { from: current, intent }),
    }
}
```

### Pattern 3: Structural Risk Filter as Defense-in-Depth Trio
**What:** Three independent heuristics — `martingale_detector`, `grid_detector`, `asymmetric_payoff_detector` — each returns `RiskFilterCheck { passed: bool, details: String }`. Composite filter is `Vec<RiskFilterCheck>` ANDed; failure of any one rejects the run.
**When to use:** SCORE-04 — runs before any scoring math.
**Example:**
```rust
pub fn run_structural_filter(report: &BacktestReport) -> RiskFilterReport {
    let checks = vec![
        martingale_detector::check(report),
        grid_detector::check(report),
        asymmetric_payoff_detector::check(report),
    ];
    let passed = checks.iter().all(|c| c.passed);
    RiskFilterReport { passed, checks }
}
```

### Pattern 4: Walk-Forward Window Stepper (Rolling)
**What:** Given a `(start, end)` period and `(train_months, test_months, step_months)`, produce a Vec of `WfoWindow { is_start, is_end, oos_start, oos_end }`. Default rolling: 12mo train, 3mo test, step 3mo (= quarterly). Stops when next test window's `oos_end > period_end`.
**When to use:** TOURN-05 + TOURN-06.
**Example:**
```rust
pub fn step_windows(
    period: (NaiveDateTime, NaiveDateTime),
    train_months: u32,
    test_months: u32,
    step_months: u32,
) -> Vec<WfoWindow> {
    use chrono::Months;
    let mut windows = Vec::new();
    let mut is_start = period.0;
    loop {
        let is_end = is_start + Months::new(train_months);
        let oos_start = is_end;
        let oos_end = oos_start + Months::new(test_months);
        if oos_end > period.1 { break; }
        windows.push(WfoWindow { is_start, is_end, oos_start, oos_end });
        is_start = is_start + Months::new(step_months);
    }
    windows
}
```

### Pattern 5: Schema-Driven Monaco YAML Autocomplete (Frontend)
**What:** Register the FROZEN `_schema.v1.json` (loaded as a static asset via Vite's `?url` import) with `monaco-yaml`'s `setDiagnosticsOptions`. Autocomplete + inline diagnostics fall out of `monaco-yaml` automatically.
**When to use:** METHOD-06 YAML mode.
**Example (frontend `monacoSetup.ts`):**
```ts
import schemaUrl from '../../methodologies/_schema.v1.json?url';
import { configureMonacoYaml } from 'monaco-yaml';
import * as monaco from 'monaco-editor';

export function setupMonacoYaml() {
  configureMonacoYaml(monaco, {
    enableSchemaRequest: true,
    schemas: [
      {
        uri: 'https://phalanx.dev/methodology/v1',  // matches $id in _schema.v1.json
        fileMatch: ['*.v1.yaml'],
        schema: undefined,                           // monaco-yaml fetches the schema URL
      },
    ],
  });
}
```
Tauri 2 webview supports this — the schema is co-located in the bundle. The `?url` import gives Vite-emitted absolute URL that the webview serves.

### Pattern 6: Form-Mode UI Generated from JSON Schema
**What:** `FormMode.tsx` reads the FROZEN schema (via the same `?url` import) and renders typed inputs per JSON Schema field. Avoids hand-coding 11 field components.
**When to use:** METHOD-06 Form mode.
**Implementation note:** Use a tiny in-house renderer (~120 lines) rather than a heavy library like `@rjsf/core` — the schema is locked at v1 and the field types are bounded (string, enum, array<string>, number with min/max, array<Parameter>). RJSF would add ~80KB; in-house is < 8KB.

### Anti-Patterns to Avoid
- **Computing scores synchronously inside the Tauri command handler** — blocks the IPC thread; use `tokio::spawn` and emit progress via Tauri event.
- **Mutating the registry `RwLock` write-side from anywhere except `services::methodology`** — concurrent saves race; service serializes through a single async mutex on top of the RwLock.
- **Storing scoring weights inline in code** — defeats Figment override path; weights live in `Config.scoring.weights` and the scorer takes them as a parameter.
- **Returning `Result<f64, ...>` from individual metrics** — use `Option<f64>` for "not computable" cases (e.g. Sharpe with zero variance) and let `compose` decide how to handle missing components (proportionally rebalance weights).
- **Using f64 for accumulating equity curve** — equity is in `Decimal` from Plan 01-01; convert to f64 only at the very end of metric computation. Drift on f64 over 50k+ trades is real.
- **Skipping the structural-risk filter "for testing"** — the filter is the contract. If a fixture fails the filter, the test must assert that fact; it must not bypass.
- **Treating "lab" mode as "no scoring"** — Lab still scores (so the leaderboard shows a number); it just doesn't *gate* on the score. The UI badge differs (`Lab-only`).
- **Bumping `schema_version` to 2 anywhere in Phase 2** — schema is FROZEN at v1 per ROADMAP. Any Phase 2 schema change is a Phase 2.x ticket, not Phase 2 work.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Linear regression for Log R² | Custom Gauss-Jordan | `Σx, Σy, Σxy, Σx², Σy²` closed-form (5 lines) | Closed-form is faster + numerically stable for small N; matrix solve is overkill |
| Sortino/Sharpe denominators | Custom variance loop | Same closed-form (Welford for Sharpe online; 2-pass for Sortino) | Standard textbook; testable in isolation |
| YAML editor | Custom textarea + regex | Monaco + monaco-yaml | Schema-driven autocomplete + inline diagnostics; user expects VS Code-like experience |
| State machine validation | If/else cascades | Exhaustive `match` on `(SeasonPhase, AdvanceIntent)` | Compiler enforces exhaustiveness; impossible to forget a transition |
| Date-range stepping | Manual NaiveDate arithmetic with leap-year handling | `chrono::Months::new(n)` + `+` operator | chrono handles month-end edge cases; bug surface eliminated |
| JSON Schema → Form UI | Reach for `@rjsf/core` (80KB) | In-house ~120-line renderer | Schema is small (11 fields), bounded field types, locked at v1 — RJSF is overkill |
| Score-breakdown bar chart | Custom SVG | Recharts (already in workspace) | Recharts handles labels, tooltips, responsive sizing; consistent with leaderboard sparklines |

**Key insight:** Phase 2 is at risk of feature-creeping into custom-rolling editors and form generators. The schema is FROZEN and small; lean on existing libraries (Monaco, Recharts) for the UI surface and on closed-form math for metrics. The novel work is the structural-risk filter, the WFO stepper, and the season state machine — those are the places to invest engineering time.

## Common Pitfalls

### Pitfall 1: Structural Risk Filter Heuristics That Reject Legitimate Strategies
**What goes wrong:** Aggressive martingale detection (e.g. "any consecutive size increase") flags any strategy that uses pyramiding for normal trend-following.
**Why it happens:** The line between "martingale" (size increases on losses) and "pyramiding" (size increases on wins) is *direction* — both increase size after multiple same-direction outcomes.
**How to avoid:** Detect martingale as **size increase after a loss-streak ≥ 2**, not "any size increase". Pyramiding (size increase after a *win*-streak) passes. Threshold: position size at trade N ≥ 1.5 × position size at trade N-1, **AND** trade N-1 was a loss, **AND** trade N-2 was a loss (or N=1 was a loss). Document the heuristic in `structural_risk.rs` so a Phase 2.x calibration round can revisit.
**Warning signs:** False-positive rate on Phase 1's existing fixtures > 5% (run during testing).

### Pitfall 2: Walk-Forward Windows Off-by-One on Period Boundaries
**What goes wrong:** Last window's OOS extends past `period_end`; or first window's IS starts before `period_start`.
**Why it happens:** Loop condition uses `<` instead of `<=`, or month arithmetic crosses year boundaries with leap-year quirks.
**How to avoid:** `chrono::Months::new(n)` + `>` strict comparison on `oos_end`; unit test with a period of exactly `train + test + step` months → expect exactly 1 window. Property test: `step_windows(period, t, k, s).iter().all(|w| w.oos_end <= period.1)`.
**Warning signs:** OOS-degradation penalty applied to a window that wraps zero trades (because OOS extended past report's data).

### Pitfall 3: Monaco Editor Bundle Bloat (50MB Worker Files in Bundle)
**What goes wrong:** Default Monaco import pulls in 100+ language workers (CSS, HTML, JSON, TS, ...) that we don't need — bundle size doubles.
**Why it happens:** Monaco's webpack config bundles every language; Vite needs the same trick.
**How to avoid:** Use `monaco-editor/esm/vs/editor/editor.api` + manually register only `yaml` via `monaco-yaml`. Configure Vite's `worker.format: 'es'` and use `monaco-editor`'s `MonacoEnvironment` to point only `yaml` worker. Bundle delta target: < 600KB gz total (currently 141KB; budget allows ~450KB more).
**Warning signs:** `vite build` output > 1MB gzipped.

### Pitfall 4: Lightweight-Charts Series Time-Type Mismatch on Score Data
**What goes wrong:** Lightweight Charts requires strictly-increasing time values; if score breakdown chart uses Recharts (categorical x-axis) we sidestep this — but if a future Phase 4 work tries to plot a score-history-over-time chart with the same primitive, time deduplication is needed (see Plan 01-04 same-second dedup).
**How to avoid:** Use Recharts (categorical) for breakdown bar chart. Reserve Lightweight Charts for time-series only.

### Pitfall 5: Free-Parameter Counting Mis-Counts Enum and Bool Parameters
**What goes wrong:** TOURN-08 "more than 5 free parameters" — easy bug: count all `parameters[]` entries. But a bool parameter has 2 values; a 5-element enum has 5 values; an int with `min=1, max=10` has 10 values. The "free" count should reflect search space.
**How to avoid:** Count = `parameters.len()` for the gate. Document in code comment that this is the "raw count" gate per SCORE-08 / TOURN-08; sensitivity check (TOURN-07) is the search-space-aware gate that flags overfitting risk *quantitatively*. Phase 2.x can refine if false positives surface.
**Warning signs:** A clearly low-overfitting methodology (e.g. ATR period + lookback + threshold + risk pct + max trades = 5 ints) is rejected as "too many parameters" by the simple count gate. Today the spec is the count gate; refine later.

### Pitfall 6: Eager-Scoring on Ingest Doubles Ingest Latency Budget
**What goes wrong:** Plan 01-04's "drop one .htm → see one row in 5s" budget includes parsing + repository write + UI update. Adding eager scoring inside the ingest critical path could push past 5s for large reports (50k+ trades).
**How to avoid:** **Decouple**: ingest writes the row, fires a Tauri event `ingest_complete { run_id }`, scoring service listens and computes asynchronously. Frontend shows score column with skeleton until score event arrives. Budget for scoring: < 2s per typical (200-500 trade) report; < 10s for 50k trade report.
**Warning signs:** Plan 01-04's INGEST-09 5s budget regresses; Lab UI feels slower after Phase 2.

### Pitfall 7: Methodology Editor Save Race With Registry Reload
**What goes wrong:** User clicks Save twice rapidly → two writes to the same file overlap → first write's reload sees the second write's bytes.
**How to avoid:** Service-layer single async mutex on save: `tokio::sync::Mutex<()>` per methodology id. The mutex serialises (file write → registry reload → respond). Pattern matches `services::ingest`'s ordering of (parse → write → emit) but with a per-id lock instead of run-id key.
**Warning signs:** Saving in quick succession produces a stale registry view; the editor's "saved" state lags one save behind.

### Pitfall 8: Tournament Mode Rejects Lab Submissions Silently
**What goes wrong:** A Lab submission accidentally triggers Tournament gates (e.g. through a misnamed Tauri command), gets rejected, user sees "200-trade gate failed" but they're in Lab where the gate doesn't apply.
**How to avoid:** `enforce_tournament_gates(submission, methodology)` is **only called** when `submission.mode == SubmissionMode::Tournament`. The Lab path goes directly to scoring without the gate. Type the mode at the Tauri command boundary (`SubmitMode::Lab | SubmitMode::Tournament`) so the lab/tournament split is impossible to confuse at the call site.

### Pitfall 9: Audit Log Grows Unboundedly
**What goes wrong:** Every score, every gate decision, every transition appends a row → audit_log is the largest table by month 6.
**How to avoid:** **Don't worry in v1.** Audit log entries are < 200 bytes each; even 1M events is < 200MB. Phase 6 can add a soft-delete sweep if needed. v1 ship-it.
**Warning signs:** None in v1 timeframe.

## Code Examples

### Example 1: Composite Score Pipeline (Rust)
```rust
// Source: synthesised from SCORE-01..04 + RESEARCH §3
use phalanx_domain::backtest::BacktestReport;
use crate::breakdown::ScoreBreakdown;
use crate::structural_risk::run_structural_filter;
use crate::compose::compose_weighted;
use crate::version::SCORING_FORMULA_VERSION;
use crate::SubmissionMode;

pub fn score_report(
    report: &BacktestReport,
    weights: &ScoringWeights,
    mode: SubmissionMode,
) -> ScoreOutcome {
    // Stage 1 — Structural risk filter (BEFORE scoring; SCORE-04)
    let filter = run_structural_filter(report);
    if !filter.passed && matches!(mode, SubmissionMode::Tournament { .. }) {
        return ScoreOutcome::RejectedStructural { filter, formula_version: SCORING_FORMULA_VERSION };
    }

    // Stage 2 — Compute individual metrics
    let metrics = ComponentMetrics {
        log_r2: metrics::log_r2(&report.equity_points),
        sharpe: metrics::sharpe(&report.equity_points),
        sortino: metrics::sortino(&report.equity_points),
        calmar: metrics::calmar(&report.equity_points, &report.summary),
        ulcer: metrics::ulcer_index(&report.equity_points),
        monthly_consistency: metrics::monthly_consistency(&report.trades),
        tail_risk_penalty: tail_risk::penalty(&report.trades, report.summary.maximal_drawdown_pct),
    };

    // Stage 3 — Compose weighted IS score
    let is_score = compose_weighted(&metrics, weights);

    // Stage 4 — OOS degradation (Tournament mode only; SCORE-03)
    let final_score = match mode {
        SubmissionMode::Tournament { oos_drop_ratio, .. } => {
            let clamped = oos_drop_ratio.clamp(0.0, 0.5);
            is_score * (1.0 - clamped)
        }
        SubmissionMode::Lab => is_score,
    };

    ScoreOutcome::Scored {
        breakdown: ScoreBreakdown {
            metrics,
            weights: weights.clone(),
            is_score,
            final_score,
            structural_filter: filter,
            formula_version: SCORING_FORMULA_VERSION,
        },
    }
}
```

### Example 2: Martingale Detector (Rust)
```rust
// Source: synthesised from SCORE-04 + RESEARCH Pitfall 1
use phalanx_domain::backtest::{Trade, Operation};

pub struct RiskFilterCheck {
    pub name: &'static str,
    pub passed: bool,
    pub details: String,
}

pub fn check(report: &BacktestReport) -> RiskFilterCheck {
    let trades: Vec<&Trade> = report.trades.iter().collect();
    let mut violations = 0_u32;

    for window in trades.windows(3) {
        let (a, b, c) = (window[0], window[1], window[2]);
        let (a_loss, b_loss) = (is_loss(a), is_loss(b));
        if a_loss && b_loss {
            // a + b were both losses; check if c's size is >= 1.5x b's
            if let (Some(b_size), Some(c_size)) = (round_trip_size(b), round_trip_size(c)) {
                if c_size >= b_size * Decimal::from_str("1.5").unwrap() {
                    violations += 1;
                }
            }
        }
    }

    let passed = violations == 0;
    RiskFilterCheck {
        name: "martingale",
        passed,
        details: if passed {
            "No size doubling after consecutive losses detected.".into()
        } else {
            format!("{} instance(s) of size ≥ 1.5x after a 2-loss streak.", violations)
        },
    }
}
```

### Example 3: Walk-Forward Window Stepper (Rust)
See Pattern 4 above. Property test:
```rust
proptest! {
    #[test]
    fn windows_never_overflow_period(
        years in 1u32..15,
        train_m in 6u32..18,
        test_m in 1u32..6,
        step_m in 1u32..6,
    ) {
        let start = NaiveDate::from_ymd_opt(2010, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
        let end = start + Months::new(years * 12);
        let windows = step_windows((start, end), train_m, test_m, step_m);
        for w in &windows {
            prop_assert!(w.oos_end <= end);
            prop_assert!(w.is_start < w.is_end);
            prop_assert!(w.is_end == w.oos_start);
            prop_assert!(w.oos_start < w.oos_end);
        }
    }
}
```

### Example 4: Methodology Save Service (Rust)
```rust
// Source: synthesised from METHOD-04 + METHOD-06 + Pitfall 7
pub async fn save_methodology(
    state: &AppState,
    id: &str,
    yaml_text: &str,
) -> Result<Methodology, AppError> {
    // Per-id mutex avoids racing concurrent saves of the same file.
    let _guard = state.registry.save_lock_for(id).lock().await;

    // 1. Validate against frozen schema (Plan 00-03's MethodologyValidator)
    let methodology = state.registry.validator().validate(yaml_text)?;
    if methodology.id != id {
        return Err(AppError::Methodology(Box::new(
            MethodologyError::IdMismatch { url_id: id.into(), file_id: methodology.id.clone() }
        )));
    }

    // 2. Atomic write — temp file + sync_all + rename
    let target = state.registry.path_for(id);
    write_atomic(&target, yaml_text.as_bytes())?;

    // 3. Reload registry (acquires the RwLock write side briefly)
    state.registry.reload().await?;

    Ok(methodology)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("yaml.tmp");
    let mut f = std::fs::File::create(&tmp)?;
    use std::io::Write;
    f.write_all(bytes)?;
    f.sync_all()?;
    std::fs::rename(&tmp, path)
}
```

### Example 5: Frontend — Monaco YAML Setup with Frozen Schema
```typescript
// Source: synthesised from METHOD-06 + Pitfall 3
import * as monaco from 'monaco-editor/esm/vs/editor/editor.api';
import { configureMonacoYaml } from 'monaco-yaml';
import schemaJson from '../../methodologies/_schema.v1.json?raw';

let configured = false;
export function setupMonacoYaml() {
  if (configured) return;
  configured = true;

  // Inline schema (rather than schemaRequest URL) to avoid fetch in webview
  configureMonacoYaml(monaco, {
    enableSchemaRequest: false,
    schemas: [
      {
        uri: 'https://phalanx.dev/methodology/v1',
        fileMatch: ['*.v1.yaml'],
        schema: JSON.parse(schemaJson),
      },
    ],
  });

  // Tell Monaco where to load only the YAML worker (Pitfall 3 — bundle bloat)
  (self as any).MonacoEnvironment = {
    getWorker(_: string, label: string) {
      if (label === 'yaml') {
        return new Worker(new URL('monaco-yaml/yaml.worker', import.meta.url), { type: 'module' });
      }
      return new Worker(new URL('monaco-editor/esm/vs/editor/editor.worker', import.meta.url), { type: 'module' });
    },
  };
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Compute scores synchronously inside a Tauri command (blocks IPC) | Tokio task + Tauri event for completion | Tauri 2 idiomatic | Lab UI stays responsive; ingest 5s budget preserved |
| Score formula hardcoded in Rust constants | Figment-loaded `ScoringWeights` injected at runtime | Plan 00-02 ships Figment | Calibration loop without rebuild; per-season weight versioning becomes possible |
| Monaco autocomplete via JSON Schema URL fetch | Inline schema (post-build co-located) | 2024+ best practice in Tauri webview | Avoids CORS + offline-first; `enableSchemaRequest: false` |
| State machine validated by ad-hoc functions | Exhaustive `match` on `(state, intent)` tuples | Rust idiom | Compiler enforces transition coverage; impossible to forget a state |
| Walk-forward windows computed inline at score time | Computed once + stored as JSON column on `scores` | Phase 2 lock | Per-window query without recompute; replay-able |

**Deprecated/outdated:**
- **Schema-form JSON UI generators (RJSF, JSONForms)** for an editor with a small frozen schema: bundle cost outweighs DX. We keep our renderer in-house.
- **Polling for score completion from frontend:** use Tauri events (Plan 01-03 pattern).
- **Recomputing scores on weight change:** Phase 2 stores the weights with the score; weight changes don't retroactively rescore. v2 adds a "recompute" admin command.

## Open Questions

1. **Score event payload shape**
   - What we know: Plan 01-03 mounted `phalanx://ingest-progress` with type-marker pattern. Same pattern works for `phalanx://score-complete`.
   - What's unclear: Should the payload carry the full breakdown or just the run_id (frontend re-fetches via `get_score_breakdown`)?
   - Recommendation: **run_id only** — frontend pulls breakdown on demand via TanStack Query. Keeps payload small + lets the chart component decide when to render.

2. **Eager scoring backpressure**
   - What we know: Phase 1 ingest is single-file at a time today.
   - What's unclear: When Phase 4 introduces batch ingest of 100+ reports, eager scoring queues up.
   - Recommendation: **Bounded `tokio::sync::Semaphore` of concurrency=4** in `services::scoring` so the scorer can't pin all CPUs during a batch ingest. Phase 2 wires the semaphore; Phase 4 verifies under load.

3. **Methodology id namespace**
   - What we know: `_schema.v1.json` requires `id` matching `^[a-z0-9][a-z0-9-]*$`.
   - What's unclear: Is `id` globally unique across methodologies, or scoped by family?
   - Recommendation: **Globally unique**. Registry rejects duplicates at load time (today's `phalanx-methodology` smoke check would fail loudly on a duplicate; verify by adding a test).

4. **Sensitivity check execution model**
   - What we know: TOURN-07 says "score must hold within tolerance under ±10% / ±20% perturbation". A literal implementation re-runs the strategy at perturbed parameters.
   - What's unclear: Does that mean re-running the MT4 backtest (impossible without external orchestration) or perturbing parameters in a synthetic micro-simulation (out of v1 scope)?
   - Recommendation: **Defer literal perturbation execution to Phase 4** when batch orchestration exists. Phase 2 ships the **gate logic** (rejects if `sensitivity_tolerance_holds == None`) and the **data structure** (`SensitivityResult { perturbations: Vec<PerturbationOutcome>, holds: bool }`) but does NOT generate perturbations. Phase 4 wires actual MT4 re-runs into the gate. Document this clearly in plan + ROADMAP.

## Validation Architecture

> Skipped — `workflow.nyquist_validation` is not declared in `.planning/config.json` (verified false-by-absence; the config keys present are `mode`, `depth`, `parallelization`, `commit_docs`, `model_profile`, `workflow.research`, `workflow.plan_check`, `workflow.verifier`).

## Sources

### Primary (HIGH confidence)
- `phalanx/src-tauri/crates/phalanx-methodology/src/` (Plan 00-03 source — schema validator, model, migrate)
- `phalanx/methodologies/_schema.v1.json` (FROZEN schema — every field for METHOD-03 verification)
- `phalanx/src-tauri/crates/phalanx-domain/src/backtest.rs` (BacktestReport / Trade / EquityPoint shape — what scoring consumes)
- `phalanx/src-tauri/migrations/20260420020000_backtest_runs.sql` (Phase 1 baseline; Phase 2 migration adds onto)
- `phalanx/src-tauri/src/config.rs` (ScoringConfig already declared; Phase 2 calibrates defaults)
- ROADMAP §Phase 2 success criteria (6 outcomes — every one mapped to a plan)
- REQUIREMENTS §METHOD-01..07, §SCORE-01..08, §TOURN-01..10 (locked REQ-IDs)
- research/SUMMARY.md §"Phase 2 Methodology Registry + Tournament Scoring (with WFO + Structural Risk Filter)" + §"Pitfalls" (4: Smoothness exploited; structural risk filter must run before scoring)
- 02-CONTEXT.md (autopilot tentative; honored as locked decisions)

### Secondary (MEDIUM confidence)
- Ulcer Index definition: Wikipedia (Peter Martin, 1987); cross-checked at [https://en.wikipedia.org/wiki/Ulcer_index](https://en.wikipedia.org/wiki/Ulcer_index)
- Calmar ratio definition: standard textbook = `annualised_return / |max_drawdown_pct|`
- Sortino ratio: standard = `(return - risk_free) / downside_deviation` where downside_deviation only includes returns below MAR (typically 0)
- Sharpe ratio: standard = `(return - risk_free) / std_deviation`
- Walk-forward optimization: standard rolling-window pattern; [QuantConnect WFO doc](https://www.quantconnect.com/docs/v2/writing-algorithms/optimization/walk-forward-optimization)
- monaco-yaml repository + setDiagnosticsOptions docs ([github.com/remcohaszing/monaco-yaml](https://github.com/remcohaszing/monaco-yaml))
- monaco-editor Vite worker setup ([Vite docs on web workers](https://vite.dev/guide/features#web-workers))

### Tertiary (LOW confidence — flagged for validation)
- Martingale detection threshold (size ≥ 1.5× after 2-loss streak) is a synthesised heuristic; calibrate against fixtures in Phase 2.x. Conservative-default per Pitfall 1.
- Grid detection algorithm: "≥ 5 orders within ±10% price band, no SL on any" — heuristic; refine with fixtures.
- Asymmetric payoff threshold: "avg_win < 0.3 × avg_loss AND win_rate > 0.7" — synthesised; calibrate.
- Eager scoring 2s budget (typical) / 10s budget (50k trades): estimate; measure during Plan 02-02 verification.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — every workspace dep already declared; Monaco/Recharts only frontend additions.
- Architecture: HIGH — pattern matches Plans 00/01; pure-crate / service / command well-established.
- Pitfalls: HIGH for the well-understood ones (Pitfall 2 OB-1, Pitfall 3 bundle bloat, Pitfall 6 latency); MEDIUM for the structural-risk false-positive rate (Pitfall 1) — needs fixture-driven calibration in Plan 02-02 and possibly Phase 2.x.

**Research date:** 2026-04-19
**Valid until:** 2026-05-19 (30 days; methodology schema FROZEN means most decisions are stable; revisit Monaco bundle deltas in Phase 4 UI pass)
