# Requirements: Phalanx

**Defined:** 2026-04-19
**Core Value:** The smoothest equity curve over 10+ years of real backtest data wins — enforced through real MT4 ingestion, mandatory out-of-sample validation, and a composite scoring formula that penalises chop, drawdown, and overfitting.

## v1 Requirements

Requirements for initial release. Each maps to roadmap phases.

### Foundation

- [ ] **FOUND-01**: Tauri 2.10+ desktop app scaffold for Windows 11 with React 19 + Vite 7 + TypeScript strict
- [ ] **FOUND-02**: Cargo workspace structured as pure-domain crates (parser, mql4-gen, scoring, tournament, methodology, domain, repository) plus thin Tauri service layer
- [ ] **FOUND-03**: SQLite store via sqlx with timestamped migrations; UUID primary keys, `created_at` / `updated_at` / `deleted_at` columns from migration 0001
- [ ] **FOUND-04**: Default storage at `%LOCALAPPDATA%/Phalanx/`; refuse to initialise database in OneDrive/Dropbox synced folders
- [ ] **FOUND-05**: Structured logging via `tracing` to `%APPDATA%/Phalanx/logs/` with daily rotation
- [ ] **FOUND-06**: Configuration via Figment (TOML + env overrides) for MT4 paths, scoring weights, demo broker settings
- [ ] **FOUND-07**: Typed Rust↔TypeScript IPC via `tauri-specta` — no untyped string command names

### Onboarding

- [ ] **ONBOARD-01**: First-run wizard guides user through MT4 install detection (no auto-discovery — user confirms `MT4/Experts/` and `MT4/tester/files/` paths)
- [ ] **ONBOARD-02**: First-run "not financial advice / past performance ≠ future results" disclaimer modal with explicit acknowledgement
- [ ] **ONBOARD-03**: First-run demo-broker enrollment — user designates a demo MT4 account; live accounts are rejected at this gate
- [ ] **ONBOARD-04**: Tickstory + Dukascopy tick-data setup wizard (non-skippable for Tournament mode; skippable for Lab mode). **Phase split**: Phase 0 ships the wizard machinery (stub modal, "set this up later" button, wiring to a placeholder Tournament action); the Tournament-mode enforcement gate is fully exercised in Phase 4 when the real Tournament UI ships and a real Tournament action is wired through the wizard-completed check.
- [ ] **ONBOARD-05**: Sample fixture import flow — bundled sample `.htm` reports let the user verify the full pipeline before running their own backtest

### MT4 Ingestion

- [ ] **INGEST-01**: Parse MT4 Strategy Tester `.htm` reports across at least 5 broker locales (EU decimal-comma, US decimal-dot, ≥1 non-Latin column header)
- [ ] **INGEST-02**: Auto-detect file encoding (UTF-8, Windows-1252, others) via `encoding_rs`
- [ ] **INGEST-03**: Extract summary metrics — initial deposit, total net profit, gross profit/loss, profit factor, expected payoff, drawdown (absolute/maximal/relative), Sharpe ratio, total trades, modelling quality, broker name, MT4 build version, symbol, period, spread
- [ ] **INGEST-04**: Extract complete trade list with timestamps, type, lot size, entry/exit prices, SL/TP, profit, balance after trade
- [ ] **INGEST-05**: Reconstruct equity curve from trade list with pre-trade and post-trade balance points
- [ ] **INGEST-06**: Trade-count validation — parsed trade count must match header total or ingestion fails loudly
- [ ] **INGEST-07**: Handle Strategy Tester optimisation reports (multiple parameter sets) as separate from single-run reports
- [ ] **INGEST-08**: Strip embedded GIF charts from `.htm` without polluting parsed data
- [ ] **INGEST-09**: Manual import flow — user picks a `.htm` file or drops it on the app window; ingested report visible in Lab within seconds
- [ ] **INGEST-10**: Modelling-quality field surfaced prominently; Tournament mode rejects reports below a configurable floor (default 90%)

### Methodology Registry

- [x] **METHOD-00**: Methodology JSON Schema frozen at `schema_version=1` with all fields locked (name, family enum, description, symbols, timeframes, parameters{kind, default, min, max}, template 1:1 binding to a `.tera` file, citations); deterministic forward-migration mechanism scaffolded (v=1 arm + atomic-rewrite helper) for future schema_version bumps
- [x] **METHOD-01**: Versioned methodology definitions stored as YAML files in `methodologies/` directory, parsed via `serde_norway`
- [x] **METHOD-02**: Frozen JSON Schema for methodology format with `schema_version` field from migration 0001; deterministic forward-migration functions per version bump
- [x] **METHOD-03**: Schema includes: name, family (SMC/ICT/SNR/Wyckoff/Donchian/Bollinger/EMA-ribbon/harmonic/stat-arb/engulfing/gap-go), description, supported symbols, supported timeframes, parameters with defaults + ranges, MQL4 template fragment slot, public source citations
- [x] **METHOD-04**: Registry loaded into `Arc<RwLock<MethodologyRegistry>>` at startup; explicit reload on save (no file watcher in v1)
- [x] **METHOD-05**: Schema validation on every load with actionable error messages pointing to file + line
- [x] **METHOD-06**: In-app methodology editor with Form mode (typed fields) and YAML mode (Monaco editor) — both write to same file
- [x] **METHOD-07**: Bundled starter library with at least 8 methodologies (SMC order blocks, ICT Silver Bullet, Malaysian SNR MTF TL, Wyckoff, Donchian breakout, Bollinger mean reversion, EMA-ribbon trend, harmonic patterns)

### Scoring Engine

- [x] **SCORE-01**: Composite score combining Log R² of equity vs linear fit (smoothness, weight 35%), Sharpe (15%), Sortino (10%), Calmar (10%), Ulcer Index (10%), monthly consistency (10%), tail-risk penalty (10%)
- [x] **SCORE-02**: Tail-risk penalty = `max_consecutive_losses × largest_dd_pct`; subtracted from raw composite
- [x] **SCORE-03**: OOS-degradation penalty in Tournament mode: `final_score = IS_score × (1 - clamp(OOS_drop_ratio, 0, 0.5))`
- [x] **SCORE-04**: Structural risk filter runs **before** scoring — rejects martingale-style position scaling, unbounded open-position growth, asymmetric payoff in wrong direction
- [x] **SCORE-05**: Minimum 200-trade gate before any backtest scores into Tournament leaderboard
- [x] **SCORE-06**: Scoring formula version locked per tournament season; version recorded with each score
- [x] **SCORE-07**: Scoring engine is a pure crate with property-based tests (proptest) and snapshot tests (insta) on fixed equity-curve fixtures
- [x] **SCORE-08**: Per-score breakdown UI showing each component contribution + final composite

### Tournament Engine

- [x] **TOURN-01**: Season state machine with phases — Submissions → Backtesting → Judging → Top-3 Selection → Forward-Test → Settlement
- [x] **TOURN-02**: Lab mode accepts any backtest range and any trade count; Tournament mode requires explicit IS+OOS split metadata
- [x] **TOURN-03**: Tournament mode rejects submissions missing IS/OOS split, modelling quality below floor, spread = 0, or fewer than 200 trades
- [x] **TOURN-04**: Locked symbol set per season (e.g. XAUUSD + GBPJPY for Diera-archetype seasons)
- [x] **TOURN-05**: Walk-forward window configurable per methodology family (default: 12mo train / 3mo test, stepped quarterly)
- [x] **TOURN-06**: Top-3 selection requires ≥70% positive OOS windows in addition to highest composite score
- [x] **TOURN-07**: Sensitivity check — score must hold within tolerance under ±10% / ±20% parameter perturbation; failures flagged
- [x] **TOURN-08**: Methodologies declaring more than 5 free parameters require explicit override flag (overfitting risk)
- [x] **TOURN-09**: Season transitions update STATE persistently; UI shows current phase and next gate
- [x] **TOURN-10**: Audit trail — every score, every gate decision, every top-3 selection logged with timestamp + scoring formula version

### MQL4 EA Generator

- [x] **GEN-01**: Render compilable `.mq4` from `(Methodology, TraderSpec)` using a template engine (Phase 0 decides askama vs Tera)
- [x] **GEN-02**: Look-ahead lint pass blocks any template referencing `Close[0]`, `Open[0]`, `High[0]`, `Low[0]`, `iClose(..,0)`, `Bid`, `Ask`, or `Volume[0]` in signal-evaluation logic — built **before** the first generator template ships; the lint runs in CI on every commit
- [x] **GEN-03**: All entry signal logic must use `shift=1` or higher; multi-timeframe lookups use `iBarShift` not `0`
- [x] **GEN-04**: Generated EA includes mandatory risk management — ATR-based position sizing, ATR-based stop-loss, max position cap, daily and total drawdown halt thresholds
- [x] **GEN-05**: Magic-number sequence allocator — SQLite-backed counter in namespace 8000000-8999999, prevents collision when running multiple EAs
- [x] **GEN-06**: Position-size validator emitted into every EA — clamps to broker min/max lot, enforces account currency conversion
- [x] **GEN-07**: Weekend-close + Friday-cutoff filter, news-blackout window, broker GMT-offset input
- [x] **GEN-08**: Atomic write to `MT4/Experts/EA_{TraderName}_{methodology_slug}.mq4`; write to temp + rename to avoid partial files
- [x] **GEN-09**: Phalanx writes generated `.mq4` files to `MT4/Experts/`; compilation is the user's responsibility via their existing Python-based MQL4 compile pipeline. Phalanx does NOT invoke `metaeditor.exe /compile`. Rescoped 2026-04-20 (see `.planning/compliance/metaeditor-eula-review.md` — resolution: N/A/SUPERSEDED).
- [x] **GEN-10**: Generated EA carries a metadata header — methodology, trader spec, generator version, scoring formula version, "synthetic curve from methodology template — actual backtest results will differ" disclaimer
- [x] **GEN-11**: "Generate Single EA" UI route + per-methodology preview of the rendered MQL4 with syntax highlighting
- [x] **GEN-12**: CI runs lint pass against all checked-in templates on every commit

### Batch Orchestration

- [ ] **BATCH-01**: Generate N EAs for N traders in a single tournament season, written in parallel via `tokio::task::JoinSet` to `MT4/Experts/`
- [ ] **BATCH-02**: User-facing instruction sheet for running Strategy Tester sequentially across the generated EAs (`tester.ini` template included)
- [ ] **BATCH-03**: Ingest a directory of `.htm` reports — parallel parse, atomic per-report transaction, progress events streamed to UI
- [ ] **BATCH-04**: Batch progress UI — total N, completed, failed (with reasons), ETA, per-report drill-in
- [ ] **BATCH-05**: Cancellation support on every long-running operation
- [ ] **BATCH-06**: Operations panel shows in-flight work across the app

### Procedural Trader Pool — Top 100 Elite Roster (selected from candidate pool)

- [ ] **POOL-01**: Active roster of exactly **100 elite traders** — the "Phalanx 100." Selected via qualifier tournament from a larger candidate pool (POOL-06/07). No procedural trader enters the active roster without passing the qualifier gate.
- [ ] **POOL-02**: Trader name generator uses real-name blocklist to avoid accidental collision with public traders
- [ ] **POOL-03**: Each trader has persistent identity (UUID), tagline, primary methodology, secondary methodologies, risk profile, instrument preferences, timeframe preferences, persistent track record across seasons
- [ ] **POOL-04**: Trader detail view shows real backtest history (no synthetic curves in v1), per-methodology performance, per-season ranking
- [ ] **POOL-05**: Roster persists across sessions; the 100 slots are stable across runs; existing traders cannot be silently regenerated; entry/exit happens only via the qualifier or replacement cycle
- [ ] **POOL-06**: Candidate pool generator — produce **500–1000 procedural traders** per qualifier round, each with archetype + methodology assignment (smooth compounder, volatile-but-profitable, niche specialist, contrarian, etc.). Configurable cap, default 600.
- [ ] **POOL-07**: Qualifier gate — every candidate runs through the **full Tournament-mode pipeline** before becoming eligible: explicit IS+OOS split, modelling quality ≥ 90%, structural risk filter pass (no martingale/grid/asymmetric payoff), ≥ 200 trades, OOS-degradation penalty applied. Top 100 by composite score are admitted to the active roster. Failed candidates are recorded in a `qualifier_log` table with the gate they failed (audit trail).
- [ ] **POOL-08**: Roster replacement cycle — at season end, traders ranking in the bottom 10 of the Phalanx 100 for **3 consecutive seasons** are eligible for replacement. Trigger a candidate-pool re-run; new top-of-pool challengers replace bottom-of-roster slots. Replacement events logged with rationale.
- [ ] **POOL-09**: Roster quality dashboard — surface the qualifier round results (how many candidates ran, how many passed each gate, distribution of composite scores, current Phalanx 100 vs candidate Top 200 cutoff). Makes the meta-tournament visible to the user.

### Hall of Fame

- [ ] **HOF-01**: Six "inspired-by" personas — Diera Almira (Malaysian SNR MTF TL), Michael Huddleston (ICT Silver Bullet), Rayner Teo (pullback trend-following), Al Brooks (bar-by-bar price action), Tom Hougaard (momentum scalping), Ross Cameron (gap-and-go)
- [ ] **HOF-02**: Each persona card carries prominent "HOF · Inspired-by" badge and explicit "not affiliated, public methodology only" disclosure
- [ ] **HOF-03**: Public-source citation links on every persona (YouTube channels, books, public PDFs); citation-link health check warns on 404s
- [ ] **HOF-04**: Zero fabricated quotes — no generated text attributed to a real person
- [ ] **HOF-05**: Real backtest curves only in v1 — synthetic Monte Carlo curves removed from real-name personas; "synthetic" badge required if a curve is template-derived
- [ ] **HOF-06**: Methodology pages for each HoF persona implement their publicly-documented rules in MQL4 (e.g. Malaysian SNR uses line-chart pivots, fresh-level rule, 2-TF confirmation, wick rejection, Quasimodo detection)
- [ ] **HOF-07**: Compliance + Legal sign-off required on every HoF card before any public release
- [ ] **HOF-08**: Documented takedown protocol for inspired-by personas (request from real trader → removal within agreed SLA)

### Forward-Test on Demo

- [ ] **FT-01**: Top-3 EAs at season-end can be designated for forward-testing on a demo broker
- [ ] **FT-02**: Multi-source demo verification before any forward-test attaches — parse `accounts.ini` for `Server=` containing "demo" pattern, query `AccountInfoInteger(ACCOUNT_TRADE_MODE)` via file bridge, cross-check broker-name against demo-pattern dictionary
- [ ] **FT-03**: Default deny — any account where demo state cannot be positively confirmed by all three sources is rejected
- [ ] **FT-04**: Re-verify demo state on every poll cycle; immediate halt + alert on state change
- [ ] **FT-05**: Persistent "DEMO ONLY" badge in app chrome whenever forward-test is active
- [ ] **FT-06**: Statement directory poller — default 5min interval, mtime-diff detection, configurable
- [ ] **FT-07**: Parse demo MT4 statements; reconstruct live equity curve; compare against backtest expectation
- [ ] **FT-08**: Forward-test divergence canary — > 30% deviation between live equity trajectory and backtest expectation triggers strategy freeze + alert
- [ ] **FT-09**: Compliance audit log table — every demo verification, every poll, every halt logged with timestamp
- [ ] **FT-10**: FT Dashboard UI — live equity per top-3 strategy, divergence visualization, halt history, configuration

### Compliance & Disclaimers

- [ ] **COMPL-01**: First-run "not financial advice / past performance ≠ future results" disclaimer with explicit acknowledgement (cannot bypass)
- [ ] **COMPL-02**: Disclaimer footer on every backtest detail screen and every exported report
- [ ] **COMPL-03**: Demo-only enforcement is a code-level invariant — no source path exists in v1 that connects to a live broker (compile-time absent, not config-disabled)
- [ ] **COMPL-04**: HoF takedown protocol document committed before any release
- [x] **COMPL-05**: MetaEditor EULA review N/A — GEN-09 rescoped 2026-04-20 to delegate compilation to the user's Python pipeline. Phalanx never invokes `metaeditor.exe`. See `.planning/compliance/metaeditor-eula-review.md` (status: N/A — SUPERSEDED).

### UI / UX

- [ ] **UI-01**: Port Phalanx visual identity from prototype — serif-italic display type, gold accents, austere dark palette, military-formation logo (no relitigation of brand decisions)
- [ ] **UI-02**: Core views — Floor (live activity), Leaderboard (sortable/filterable), Trader Detail (compare equity curves), Strategy Lab (single-EA generation + scoring), Tournament (season management), Live Book (top-3 + forward-test status), Hall of Fame (inspired-by personas), Methodology Editor, Settings
- [ ] **UI-03**: Equity-curve charts via Lightweight Charts (TradingView, ~45KB canvas) for backtest detail; Recharts for leaderboard sparklines and bars
- [ ] **UI-04**: LTTB downsampling for any equity series > 500 points before transfer to UI; binary IPC for payloads > 100KB
- [ ] **UI-05**: Frontend state via Zustand 5 + TanStack Query 5; Tauri events trigger query invalidation, not polling
- [ ] **UI-06**: All long-running operations show progress + cancellation; no spinners-without-feedback
- [ ] **UI-07**: Lab vs Tournament mode toggle is prominent; Tournament-specific gates (IS/OOS, modelling quality, structural risk) visible from Lab too

### Quality

- [ ] **QUAL-01**: Pure-domain crates have unit tests covering scoring fixtures, parser broker-locale fixtures, generator template snapshots; full suite runs in <1s
- [ ] **QUAL-02**: Property-based tests (proptest) on scoring engine (monotonicity, bounds, edge cases) and MQL4 generator (compiles for every methodology × every symbol)
- [ ] **QUAL-03**: Integration test — fixture report → parsed → scored → leaderboard updated end-to-end
- [ ] **QUAL-04**: Snapshot tests (insta) on parser output for every broker-locale fixture
- [ ] **QUAL-05**: CI runs `cargo nextest`, `cargo deny`, frontend `vitest`, generator lint pass on every commit

## v2 Requirements

Deferred to future release. Tracked but not in current roadmap.

### AI Trader Agents

- **AI-01**: Each trader persona invokes Claude API to research methods, write MQL4, iterate on backtest results
- **AI-02**: Cost-budgeting layer — token allocation per trader per season, configurable
- **AI-03**: Trader memory — persistent learnings carried across seasons
- **AI-04**: Trader collaboration — top traders can publish findings consumed by others

### Cloud Sync

- **SYNC-01**: Optional cloud sync layer for traders, methodologies, scores, EA library
- **SYNC-02**: Conflict resolution via last-write-wins + soft-delete tombstones
- **SYNC-03**: Auth + per-user namespace
- **SYNC-04**: Web companion view (read-only leaderboard share)

### Live Trading

- **LIVE-01**: Top-3 EAs can attach to a live broker account (separate Compliance + Legal pass required)
- **LIVE-02**: Real-money risk controls — max per-trade, max daily loss, kill-switch
- **LIVE-03**: Real-time equity tracking and alert system
- **LIVE-04**: Per-jurisdiction compliance gates (UK FCA, EU MiFID II, APAC ASIC/MAS)

### Multi-User

- **MULTI-01**: Account system with per-user roster + leaderboard
- **MULTI-02**: Public tournament with shared methodology pool
- **MULTI-03**: Web platform alongside desktop app

### Quality of Life

- **QOL-01**: File-watcher auto-ingestion (after parser hardened against 5+ brokers, zero parser bugs for 4 weeks)
- **QOL-02**: MT5 support
- **QOL-03**: macOS / Linux builds (only if non-MT4 ingestion path emerges)
- **QOL-04**: Full DLL or socket bridge to MT4 for real-time data flow
- **QOL-05**: Mobile companion app (read-only)

## Out of Scope

Explicitly excluded. Documented to prevent scope creep.

| Feature | Reason |
|---------|--------|
| Synthetic / Monte Carlo curves passed off as real backtests | The prototype's failure mode — explicitly killed in v1; no synthetic curves in scoring or on real-name personas |
| Real money / live broker in v1 | Compliance gate; live execution requires separate Compliance + Legal review |
| Real Claude API calls per trader (v1) | Cost economics + orchestration unproven; deferred to v2 |
| Cloud sync engine (v1) | YAGNI; v1 designs schema for sync-readiness (UUID + timestamps) but ships no sync layer |
| Multi-user / web platform (v1) | v1 is single-user local desktop power tool |
| File-watcher auto-ingestion (v1) | Manual import is the smallest viable; watcher comes after parser hardened |
| Custom MQL4 DLL or socket bridge to MT4 | Over-engineering for v1; manual export/import works |
| MQL5 / MetaTrader 5 | Focus on MT4 ecosystem first |
| In-browser MQL4 VM | Real MT4 Strategy Tester is the source of truth |
| Auto-discovery of MT4 install paths | Security risk; user confirms paths at first run |
| Telemetry / analytics phoning home | Privacy + trust violation for a local-first tool |
| Fabricated quotes attributed to real traders | Defamation risk; methodology-only attribution model |
| Auto-update without code signature | Supply chain risk; signed updates only |
| Mobile / tablet UI | Desktop-first; mobile companion is v2+ |

## Traceability

Which phases cover which requirements. Each REQ-ID maps to exactly one phase.

| Requirement | Phase | Status |
|-------------|-------|--------|
| FOUND-01 | Phase 0 | Pending |
| FOUND-02 | Phase 0 | Pending |
| FOUND-03 | Phase 0 | Pending |
| FOUND-04 | Phase 0 | Pending |
| FOUND-05 | Phase 0 | Pending |
| FOUND-06 | Phase 0 | Pending |
| FOUND-07 | Phase 0 | Pending |
| ONBOARD-01 | Phase 0 | Pending |
| ONBOARD-02 | Phase 0 | Pending |
| ONBOARD-03 | Phase 0 | Pending |
| ONBOARD-04 | Phase 0 | Pending |
| ONBOARD-05 | Phase 0 | Pending |
| INGEST-01 | Phase 1 | Pending |
| INGEST-02 | Phase 1 | Pending |
| INGEST-03 | Phase 1 | Pending |
| INGEST-04 | Phase 1 | Pending |
| INGEST-05 | Phase 1 | Pending |
| INGEST-06 | Phase 1 | Pending |
| INGEST-07 | Phase 1 | Pending |
| INGEST-08 | Phase 1 | Pending |
| INGEST-09 | Phase 1 | Pending |
| INGEST-10 | Phase 1 | Pending |
| METHOD-00 | Phase 0 | Complete |
| METHOD-01 | Phase 2 | Complete |
| METHOD-02 | Phase 2 | Complete |
| METHOD-03 | Phase 2 | Complete |
| METHOD-04 | Phase 2 | Complete |
| METHOD-05 | Phase 2 | Complete |
| METHOD-06 | Phase 2 | Complete |
| METHOD-07 | Phase 2 | Complete |
| SCORE-01 | Phase 2 | Complete |
| SCORE-02 | Phase 2 | Complete |
| SCORE-03 | Phase 2 | Complete |
| SCORE-04 | Phase 2 | Complete |
| SCORE-05 | Phase 2 | Complete |
| SCORE-06 | Phase 2 | Complete |
| SCORE-07 | Phase 2 | Complete |
| SCORE-08 | Phase 2 | Complete |
| TOURN-01 | Phase 2 | Complete |
| TOURN-02 | Phase 2 | Complete |
| TOURN-03 | Phase 2 | Complete |
| TOURN-04 | Phase 2 | Complete |
| TOURN-05 | Phase 2 | Complete |
| TOURN-06 | Phase 2 | Complete |
| TOURN-07 | Phase 2 | Complete |
| TOURN-08 | Phase 2 | Complete |
| TOURN-09 | Phase 2 | Complete |
| TOURN-10 | Phase 2 | Complete |
| GEN-01 | Phase 3 | Complete |
| GEN-02 | Phase 3 | Complete |
| GEN-03 | Phase 3 | Complete |
| GEN-04 | Phase 3 | Complete |
| GEN-05 | Phase 3 | Complete |
| GEN-06 | Phase 3 | Complete |
| GEN-07 | Phase 3 | Complete |
| GEN-08 | Phase 3 | Complete |
| GEN-09 | Phase 3 | Complete (SUPERSEDED) |
| GEN-10 | Phase 3 | Complete |
| GEN-11 | Phase 3 | Complete |
| GEN-12 | Phase 3 | Complete |
| BATCH-01 | Phase 4 | Pending |
| BATCH-02 | Phase 4 | Pending |
| BATCH-03 | Phase 4 | Pending |
| BATCH-04 | Phase 4 | Pending |
| BATCH-05 | Phase 4 | Pending |
| BATCH-06 | Phase 4 | Pending |
| POOL-01 | Phase 4 | Pending |
| POOL-02 | Phase 4 | Pending |
| POOL-03 | Phase 4 | Pending |
| POOL-04 | Phase 4 | Pending |
| POOL-05 | Phase 4 | Pending |
| POOL-06 | Phase 4 | Pending |
| POOL-07 | Phase 4 | Pending |
| POOL-08 | Phase 4 | Pending |
| POOL-09 | Phase 4 | Pending |
| UI-01 | Phase 4 | Pending |
| UI-02 | Phase 4 | Pending |
| UI-03 | Phase 4 | Pending |
| UI-04 | Phase 4 | Pending |
| UI-05 | Phase 4 | Pending |
| UI-06 | Phase 4 | Pending |
| UI-07 | Phase 4 | Pending |
| FT-01 | Phase 5 | Pending |
| FT-02 | Phase 5 | Pending |
| FT-03 | Phase 5 | Pending |
| FT-04 | Phase 5 | Pending |
| FT-05 | Phase 5 | Pending |
| FT-06 | Phase 5 | Pending |
| FT-07 | Phase 5 | Pending |
| FT-08 | Phase 5 | Pending |
| FT-09 | Phase 5 | Pending |
| FT-10 | Phase 5 | Pending |
| HOF-01 | Phase 5 | Pending |
| HOF-02 | Phase 5 | Pending |
| HOF-03 | Phase 5 | Pending |
| HOF-04 | Phase 5 | Pending |
| HOF-05 | Phase 5 | Pending |
| HOF-06 | Phase 5 | Pending |
| HOF-07 | Phase 5 | Pending |
| HOF-08 | Phase 5 | Pending |
| COMPL-01 | Phase 0 | Pending |
| COMPL-02 | Phase 6 | Pending |
| COMPL-03 | Phase 0 | Pending |
| COMPL-04 | Phase 5 | Pending |
| COMPL-05 | Phase 0 | Pending |
| QUAL-01 | Phase 0 | Pending |
| QUAL-02 | Phase 0 | Pending |
| QUAL-03 | Phase 0 | Pending |
| QUAL-04 | Phase 0 | Pending |
| QUAL-05 | Phase 0 | Pending |

**Coverage:**
- v1 requirements: **110 total** (POOL category grew 5→9 when the Phalanx 100 elite-roster + qualifier-tournament filtering model replaced the flat 180-trader pool; per-category: FOUND 7 + ONBOARD 5 + INGEST 10 + METHOD 8 + SCORE 8 + TOURN 10 + GEN 12 + BATCH 6 + POOL 9 + HOF 8 + FT 10 + COMPL 5 + UI 7 + QUAL 5 = 110)
- Mapped to phases: **106** (100% coverage, zero orphans, zero duplicates)
- Unmapped: **0**

**Notes on cross-cutting REQ-IDs:**
- COMPL and QUAL appear cross-cutting in spirit but each REQ-ID has a single primary-work phase where its deliverable lands; downstream phases consume the artifact rather than re-doing the work.
- METHOD-00 (schema freeze) lands in Phase 0 as the architectural keystone that unblocks Phase 2's METHOD-01..07 work; the schema is locked at `schema_version=1` in Phase 0 and Phase 2 builds the registry + editor + additional methodologies on top of an immovable shape.
- COMPL-01 (first-run disclaimer): first-class deliverable in Phase 0.
- COMPL-02 (footer on every backtest screen + every exported report): final-pass audit lands in Phase 6 because the full set of screens isn't known until Phase 5 closes.
- COMPL-03 (demo-only is compile-time absent): established as a code-level invariant in Phase 0 (no live code path is ever written); audited again in Phase 5 as part of FT-02/FT-03.
- COMPL-04 (HoF takedown protocol document): must be committed before HoF release in Phase 5.
- COMPL-05 (MetaEditor EULA review): RESOLVED 2026-04-20 as N/A. GEN-09 rescoped — Phalanx delegates `.mq4` compilation to the user's Python pipeline. No EULA exposure.
- QUAL-01 to QUAL-05: test infrastructure stood up in Phase 0 (CI green from day one); each subsequent phase adds its own tests onto that infrastructure as part of the phase's normal work, not as a separate REQ-ID.

---
*Requirements defined: 2026-04-19*
*Last updated: 2026-04-19 — traceability mapped to 7-phase roadmap; total REQ-ID count corrected from 91 to 105; METHOD-00 added during Phase 0 planning to formally own the schema-freeze deliverable (count now 106)*
