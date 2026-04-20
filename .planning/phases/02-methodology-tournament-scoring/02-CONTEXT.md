---
tentative: true
generated_by: autopilot/20260419-221845 (iter 4)
generated_reason: "Autopilot Route B — no CONTEXT.md, no opportunity for /gsd:discuss-phase mid-run. Decisions auto-derived from PROJECT.md + REQUIREMENTS.md + ROADMAP.md + research SUMMARY.md (Phase 2 implications mapped) + Phase 0 schema work (METHOD-00 frozen) + Phase 1 parser work (BacktestRunDetail.trades + equity_points wire format). User reviews + ACKs in REVIEW-20260419-221845.md morning queue."
---

# Phase 2: Methodology Registry + Tournament Scoring + WFO — Context

**Gathered:** 2026-04-20 (autopilot tentative)
**Status:** Ready for planning (tentative — pending human ACK)

<domain>
## Phase Boundary

Ship the architectural keystone — methodology registry (built on the frozen Phase 0 schema), composite scoring engine with structural risk filter and walk-forward / OOS-degradation penalty, and tournament season state machine. Walk-forward and the structural risk filter MUST ship in v1; retrofitting later means re-scoring history. Methodology JSON Schema FREEZES at this phase's exit (it was technically frozen at Phase 0 by METHOD-00; Phase 2 is when downstream consumers — generator, scorer, trader pool — start consuming it).

Requirements covered: METHOD-01..07, SCORE-01..08, TOURN-01..10 (25 total).

</domain>

<decisions>
## Implementation Decisions (tentative — auto-derived)

### Methodology Registry

- **Already started by Phase 0** — schema FROZEN at v1, sample YAML validates at startup. Phase 2 builds the FULL registry on top.
- **Storage**: YAML files in `phalanx/methodologies/` directory; Phase 0 ships 1 sample (Donchian breakout); Phase 2 expands to ≥8 starter methodologies (per METHOD-07: SMC order blocks, ICT Silver Bullet, Malaysian SNR MTF TL, Wyckoff, Donchian breakout, Bollinger MR, EMA-ribbon, harmonic patterns).
- **Loading**: `Arc<RwLock<MethodologyRegistry>>` held at startup; explicit reload on user save (no file watcher in v1 — race conditions per RESEARCH).
- **In-app editor**: Form mode (typed fields → schema-driven UI) + YAML mode (Monaco editor with schema-driven autocomplete). Both write to the same file; atomic `temp + rename` to avoid partial writes.
- **Schema validation on every load**: actionable errors point to file + line + offending field. The `phalanx-methodology` crate from Phase 0 already does this — Phase 2 wires it into the editor flow.

### Scoring Engine

- **Pure-domain crate `phalanx-scoring`** (already stubbed in Phase 0). Phase 2 fully populates.
- **Composite formula**: per SCORE-01 weights — Log R² 35% + Sharpe 15% + Sortino 10% + Calmar 10% + Ulcer Index 10% + monthly consistency 10% + tail-risk penalty 10%. Weights are configurable via Figment (Phase 0's `ScoringWeights` struct with placeholder defaults; Phase 2 calibrates against fixtures).
- **Tail-risk penalty** (SCORE-02): `max_consecutive_losses × largest_dd_pct`; subtracted from raw composite.
- **OOS-degradation penalty** (SCORE-03): `final_score = IS_score × (1 - clamp(OOS_drop_ratio, 0, 0.5))`. Applied only in Tournament mode.
- **Structural risk filter** (SCORE-04): runs **BEFORE** scoring. Detects martingale-style position scaling, unbounded open-position growth, asymmetric payoff in wrong direction. Returns Pass/Fail with reason. Tournament mode rejects on Fail; Lab mode logs warning + scores anyway.
- **Minimum 200-trade gate** (SCORE-05): below this, no Tournament eligibility.
- **Scoring formula version locked per season** (SCORE-06): version recorded with each score. Schema migration drops old scores or marks them stale on formula change.
- **Property-based tests** (SCORE-07): proptest covering monotonicity (more profit → higher score), bounds (score ∈ [0,1]), edge cases (all-zero curve, single trade, single-day).
- **Per-score breakdown UI** (SCORE-08): show every component contribution + final composite + which structural-risk gates passed/failed.

### Tournament Engine

- **Pure-domain crate `phalanx-tournament`** (already stubbed in Phase 0).
- **Season state machine** (TOURN-01): Submissions → Backtesting → Judging → Top-3 Selection → Forward-Test → Settlement. Each transition is explicit; no auto-advance.
- **Lab vs Tournament mode** (TOURN-02): Lab accepts any backtest range, any trade count, any modelling quality. Tournament requires explicit IS+OOS split metadata + modelling quality ≥ floor + spread > 0 + ≥ 200 trades + structural risk filter pass.
- **Locked symbol set per season** (TOURN-04): e.g. XAUUSD + GBPJPY for Diera-archetype seasons. Defined in season config.
- **Walk-forward window** (TOURN-05): default 12mo train / 3mo test, stepped quarterly. Configurable per methodology family.
- **Top-3 selection** (TOURN-06): requires ≥70% positive OOS windows + highest composite score.
- **Sensitivity check** (TOURN-07): score must hold within tolerance under ±10% / ±20% parameter perturbation; failures flagged.
- **Free-parameter cap** (TOURN-08): methodologies with >5 free parameters need explicit override flag (overfitting signal).
- **Persistent season state** (TOURN-09): SQLite tables for seasons + season transitions; UI shows current phase + next gate.
- **Audit trail** (TOURN-10): every score, every gate decision, every top-3 selection logged with timestamp + scoring formula version.

### Mode separation (Lab vs Tournament — load-bearing)

The Lab/Tournament toggle established in Phase 1's UI gets backend teeth in Phase 2:
- Lab mode: scoring engine still runs but doesn't enforce gates. Score is informational. No structural risk filter blocking. No OOS-degradation penalty applied.
- Tournament mode: ALL gates enforced. Structural risk filter REJECTS martingale/grid before scoring. OOS-degradation penalty applied. Below-floor modelling quality REJECTED.

### UI surfaces in Phase 2

- **Methodology Editor** (METHOD-06): Form mode + YAML mode (Monaco); schema-driven autocomplete; reload-on-save.
- **Score breakdown panel** on every BacktestRunDetail (Lab leaderboard already shows the composite; Phase 2 adds the breakdown drilldown).
- **Tournament view** with season state machine: phase indicator, gate decisions log, top-3 selection panel.
- **Configuration view** for scoring weights + tournament thresholds (Figment-backed).

### Claude's Discretion

- Exact UI design for methodology editor (Monaco vs custom; specific schema-driven autocomplete approach)
- Internal Rust module boundaries within `phalanx-scoring` (planner picks)
- Specific structural-risk filter heuristics (martingale detection threshold, grid detection algorithm — research will inform)
- Whether to compute scores eagerly on ingest or lazily on Tournament submission
- Tournament season UI route layout

</decisions>

<specifics>
## Specific Ideas

- **Walk-forward windows MUST ship in v1** — retrofitting means re-scoring entire historical leaderboard. Plan-checker should treat this as a hard exit gate.
- **Structural risk filter goes BEFORE scoring**, not inside. The whole point is to reject martingale/grid strategies whose smooth curves would game the score.
- **Score breakdown UI** matters because users will distrust a black-box composite. Show how each component contributed.
- **Methodology Editor is the only place users touch YAML directly** — Form mode should be the default path. Power users get YAML mode.
- **Tournament season is THE narrative loop** of the product. UI should make the current phase obvious + show what's needed to advance.

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets (from Phases 0 + 1)
- `phalanx-methodology` crate: schema validator + sample YAML loaded at startup; ready for editor consumption
- `phalanx-scoring` crate stub
- `phalanx-tournament` crate stub
- `phalanx-domain::backtest`: full type set (BacktestReport, Trade, EquityPoint, SummaryMetrics) — scoring consumes these directly
- `phalanx-repository::backtest_runs` + `optimization_runs`: Phase 1's repository; Phase 2 ADDS `scores`, `tournament_seasons`, `season_transitions` modules
- `Config.tournament.modelling_quality_floor_pct` already exists from Phase 1; Phase 2 ADDS scoring weights + structural-risk thresholds
- AppError already has `Methodology` + `Parser` + `Repository` + `AlreadyImported` variants; Phase 2 ADDS `Scoring` + `Tournament` + `RegistryReload` variants
- Lightweight Charts patterns established in Lab view; reuse for score breakdown bar charts
- TanStack Query + Tauri events pattern established for live updates

### Established Patterns
- Pure-domain crate per concern; thin Tauri service layer for I/O
- `[workspace.lints.clippy] result_large_err = "allow"` (already in workspace Cargo.toml)
- Forward-only migrations under `src-tauri/migrations/`
- tauri-specta for typed IPC; bindings.ts regen via `pnpm bindings`
- Atomic git commits per task; SUMMARY.md per plan
- Phalanx visual identity (serif-italic display, gold accents, austere dark)
- Vitest for frontend, cargo nextest + insta + proptest for Rust

### Integration Points
- New repository modules: `scores.rs`, `tournament_seasons.rs`, `season_transitions.rs`
- New migration: `20260420030000_scoring_and_tournament.sql` (forward-only)
- New `phalanx-methodology` API: editor save endpoint, registry reload endpoint
- New Tauri commands: ~10-15 (score_run, get_breakdown, list_methodologies, save_methodology, validate_methodology, list_seasons, create_season, advance_season_phase, get_season_state, list_tournament_submissions, etc.)
- New frontend routes: `src/methodology/`, `src/tournament/`
- Score breakdown panel embeds in existing `src/lab/ReportDetail.tsx`

</code_context>

<expert_review>
## Expert Roundtable Review

Skipped — autopilot mid-run cannot run interactive roundtable. Decisions are tentative; user reviews via REVIEW queue.

</expert_review>

<deferred>
## Deferred Ideas

- AI trader agents that author methodologies via Claude API (v2 — POOL/LIVE work)
- Cloud-sync of methodology library across machines (v2)
- Methodology marketplace / sharing (v2)
- Per-methodology version control (Phase 2 ships single version per methodology; v2 could add semver)
- Real-time score recomputation during backtest (currently post-ingest only)
- Backtest re-run with updated weights without re-ingesting (compute-from-stored is the right pattern; defer to Phase 2 plan-phase decision)

</deferred>

---

*Phase: 02-methodology-tournament-scoring*
*Context gathered: 2026-04-20 (autopilot tentative)*
