# Project Research Summary

**Project:** Phalanx — local-first desktop trading-strategy tournament platform
**Domain:** Retail-quant power tool: MT4 backtest ingestion + MQL4 EA generation + composite-smoothness tournament + demo forward-test
**Researched:** 2026-04-19
**Confidence:** HIGH (Tauri/Rust stack, vertical-slice architecture, MT4 pitfalls); MEDIUM (tournament-exploit defenses, non-US compliance)

## Executive Summary

Phalanx is a single-user Tauri 2.x desktop application that runs hundreds of named trading personas through real MT4 Strategy Tester backtests, ranks them on a composite smoothness-weighted score with mandatory walk-forward validation, generates MQL4 Expert Advisors directly to `MT4/Experts/`, and graduates the top three each season to a demo-broker forward-test loop. The recommended build sits on Tauri 2.10.3 + tauri-plugin-sql 2.4.0 + React 19 + Vite 7 + Tailwind v4 + shadcn/ui on the frontend, with a Cargo workspace of pure-domain crates (parser, mql4-gen, scoring, tournament, methodology, domain, repository) wrapped by a thin Tauri service layer in Rust. The methodology YAML registry is the architectural keystone: three subsystems (generator, scorer, trader pool) consume it, so the schema must freeze before MQL4 generation begins or every downstream artefact has to be rewritten.

Two unsolved-by-the-ecosystem problems define the build: there is **no mainstream Rust crate for parsing MT4 `.htm` Strategy Tester reports**, so the parser is irreducibly bespoke and must pass a fixture suite spanning at least five broker locales (decimal commas vs dots, Windows-1252 vs UTF-8, divergent column orders) before Phase 1 can close; and **walk-forward / out-of-sample-degradation penalty must ship in v1**, because retrofitting it later means re-scoring the entire historical leaderboard and destroying user trust. The smooth-curve thesis itself contains a trap — martingale and grid strategies produce the smoothest curves in the world right up until they don't — so a structural risk filter has to run *before* scoring, not just inside the metrics. Demo-only enforcement is the third critical gate: code path for live trading should literally not exist in v1, with multi-source verification (`accounts.ini` + `ACCOUNT_TRADE_MODE` + broker-name pattern) and re-verification on every poll.

The dominant risks are (a) silent score corruption from synthetic-tick backtests, look-ahead bias in generated MQL4, and locale-dependent parser failures; (b) reputational/legal exposure from "inspired-by" Hall of Fame personas drifting into fabricated quotes or apparent endorsements; (c) compliance bypass on the demo-only flag if it lives anywhere user-editable. Mitigation is design-time, not test-time: lint passes in the generator, fixture-driven parser tests, multi-source demo verification, and a Compliance + Legal review of every Hall of Fame card before any release. The vertical-slice build order (one trader → one report → one score → one row before the second of anything) is non-negotiable.

## Key Findings

### Recommended Stack

Tauri 2 desktop shell (8 MB vs Electron's 120 MB+, native FS access for `MT4/Experts/`, Rust core matches CPU-bound workload). Frontend keeps prototype's React+Tailwind, upgraded to React 19 + Vite 7 + Tailwind v4 + shadcn/ui (own-the-source primitives required because Phalanx serif-italic + gold visual identity is locked). Rust does parsing, scoring, codegen, sqlx-backed SQLite, and forward-test poller.

**Core technologies:**
- **Tauri 2.10.3 + tauri-plugin-sql 2.4.0** — 8 MB bundle, native FS, sqlx-backed SQLite plugin (released 2026-04-04, MSRV 1.77.2)
- **React 19 + Vite 7 + TypeScript 5.7 strict + `noUncheckedIndexedAccess`** — prototype is React; Vite 7 ships Rolldown
- **Tailwind v4 + shadcn/ui (Tailwind v4 build)** — locked brand identity needs owned primitives
- **Zustand 5 + TanStack Query 5** — 3 KB UI store + async cache for `invoke()` calls
- **Lightweight Charts 5 (45 KB canvas) for equity curves; Recharts 2 for leaderboard bars** — never feed Recharts the 50k-point series
- **rusqlite 0.32 (bundled) for batch Rust paths + tauri-plugin-sql for direct JS reads** — split is intentional
- **scraper 0.20 + encoding_rs + rust_decimal 1.36** — html5ever permissive parser, locale-aware decode, decimal-precision money math
- **serde_norway 0.9** — `serde_yaml` archived 2024; `serde_yml` carries RUSTSEC-2025-0068 (unsound + unmaintained)
- **askama 0.12 vs Tera 1** — open Phase 0 decision (STACK.md prefers compile-time askama; ARCHITECTURE.md prefers runtime-editable Tera)
- **proptest + insta + cargo-nextest + cargo-deny** in CI

**Phase 0 verifications:** tauri-specta API stability on Tauri 2; sqlx vs tauri-plugin-sql interaction (avoid double-linking system libsqlite3); Tauri 2 dynamic FS scope extension API.

### Expected Features

Phalanx sits at the intersection of three mature categories — backtest analyzers (FXBlue, Earnforex, Myfxbook), MQL4 EA generators (StrategyQuant X, EA Studio, FSB Pro), tournament/leaderboard quant platforms (QuantConnect Quant League). No competitor combines all three with a documented smooth-curve thesis. That intersection is the moat.

**Must have (table stakes):**
- MT4 `.htm` Strategy Tester ingestion across 5+ broker locales (the foundation; everything depends on it)
- Equity curve visualisation, composite scoring (Sharpe/Sortino/Calmar/MaxDD), trade log, drawdown analysis
- Persistent SQLite store with UUID PKs + `created_at`/`updated_at`/`deleted_at` from migration 0001
- Methodology library, MQL4 EA generation to `MT4/Experts/`, tournament/leaderboard with seasons
- Forward-test on demo broker with hard demo-only enforcement
- Disclaimers + first-run "not financial advice" gate

**Should have (differentiators):**
- **Mandatory walk-forward / OOS in Tournament mode** with OOS-degradation penalty in score
- **Smoothness-weighted composite score** (Log R² + Ulcer + monthly consistency) with structural risk filter that runs *before* scoring
- **Methodology registry as user-editable YAML** in `methodologies/` — diffable, git-friendly, schema-validated
- **Hall of Fame inspired-by personas** (Diera Almira, ICT, Rayner Teo, Al Brooks, Tom Hougaard, Ross Cameron) with citations + "inspired-by" badges, no fabricated quotes
- **180+ procedural trader pool** with archetype-aligned methodology assignments
- **Lab vs Tournament mode separation** — Lab permissive; Tournament enforces IS+OOS, OOS-degradation, structural risk filter
- **Batch orchestration of 100+ EAs** through Strategy Tester

**Defer (v1.x → v2+):**
- File-watcher auto-ingestion (after parser hardened against 5+ brokers, zero parser bugs for 4 weeks)
- AI-driven trader agents (real Claude API per persona — cost economics + orchestration unproven)
- Cloud sync engine (schema is sync-ready; layer is v2)
- Live broker / real money (separate Compliance + Legal pass + jurisdiction strategy)
- MT5 support, marketplace, multi-user/web, mobile

### Architecture Approach

Single-process Tauri 2 app with three durable layers: React/Vite UI (read-only by default, dispatches typed Tauri commands via tauri-specta), Rust core organized as Cargo workspace of pure-domain crates plus thin tauri service layer, SQLite as single source of truth (UUID PKs + soft-delete from day one). Methodology YAML registry — loaded at startup, validated against frozen JSON Schema, held in `Arc<RwLock<MethodologyRegistry>>` — is the API contract between generator, scorer, and procedural trader pool. **Vertical-slice build order is non-negotiable.**

**Major components:**
1. **`phalanx-mt4-parser` (pure crate)** — `.htm` → typed `BacktestReport`; locale + encoding detection; 5+ broker fixture suite; no I/O
2. **`phalanx-mql4-gen` (pure crate)** — `Methodology + TraderSpec` → compilable `.mq4`; lint pass for look-ahead bias before write
3. **`phalanx-scoring` (pure crate)** — composite score (Log R² + Sharpe + Sortino + Calmar + Ulcer + monthly consistency + tail-risk + OOS-degradation); structural risk filter runs first
4. **`phalanx-tournament` (pure crate)** — season state machine, IS/OOS gates, locked symbol set, top-3 selection, scoring-formula version lock
5. **`phalanx-methodology`** — YAML loading, JSON Schema validation, explicit reload on save (no file watcher in v1 — race conditions)
6. **`phalanx-domain` + `phalanx-repository`** — shared types + sqlx wrappers, soft-delete helpers, transactional service entry points
7. **Service layer** — use-case orchestration, `sqlx::Transaction` boundaries, Tauri event emission; the only place I/O happens
8. **Command layer** — thin `#[tauri::command]` wrappers (5-15 lines); tauri-specta exports typed bindings to TypeScript
9. **Forward-test service** — demo statement directory poller, multi-source demo verification gate, statement parsing, Tauri events for live equity ticks

### Critical Pitfalls

1. **Synthetic-tick backtests masquerading as real (the 25% modelling-quality trap)** — MT4's "Every tick" mode interpolates fake intra-bar ticks. **Avoid:** parser MUST extract `Modeling quality` field; Tournament rejects < 99% (configurable floor 90%); first-run wizard ships Tickstory + Dukascopy setup before first Tournament backtest; quality-warning badge.
2. **Look-ahead bias in MQL4 generator (`Close[0]` / `iClose(..,0)` in signal logic)** — fantasy backtests that die in forward-test. **Avoid:** generator template lint pass blocks `Close[0]`/`Open[0]`/`iClose(..,0)`/`Bid`/`Ask` in signal sections; mandatory `shift=1`; multi-TF `iBarShift` not `0`; forward-test divergence canary > 30% freezes strategy. **Build the lint BEFORE writing the first generator template.**
3. **Overfitting via in-sample-only optimization** — hundreds of traders × dozens of methodologies × parameter optimization mathematically guarantees noise-fitted "winners" if scored IS only. **Avoid:** Tournament rejects submissions lacking IS/OOS/forward split; `IS_score * (1 - degradation_penalty)` enforced; rolling 12mo train / 3mo test stepped quarterly; ≥ 70% positive OOS windows for top-3; ±10%/±20% sensitivity check; ≤ 5 free parameters; scoring formula version locked per season. **WFO must ship in v1 — retrofitting means re-scoring history.**
4. **Smoothness metric exploited by hidden-tail-risk strategies (martingale, grid)** — smoothest curves in world come from strategies hiding tail risk. **Avoid:** structural risk filter runs **before** scoring (martingale-style position scaling, unbounded open-position growth, asymmetric payoff in wrong direction → reject); tail-risk metrics (`max_consecutive_losses`, `worst_month_return`, `largest_single_loss_pct`) added to composite; `tail_penalty = max(loss_streak * largest_dd_pct)` subtracted; minimum 200-trade gate; survival gate before "Hall of Performance" graduation.
5. **Demo-only enforcement bypassed by user flag manipulation** — boolean in SQLite is trivially flipped; account number alone doesn't distinguish demo from live. **Avoid:** multi-source verification (parse `accounts.ini` `Server=` for "demo" pattern + query `AccountInfoInteger(ACCOUNT_TRADE_MODE)` via file bridge + cross-check broker-name profile); refuse any account where demo cannot be positively confirmed (default deny); display verified state every session; re-verify every poll cycle; audit log to `compliance_log`; **code path for live literally does not exist in v1** (compile-time absent, not config-disabled).

Other heavy hitters: parser fragility across broker locales (5+ broker fixture rule is Phase 1 exit criterion, non-negotiable); spread/slippage/commission ignored (Tournament rejects spread=0); persona drift toward fabricated quotes (no generated quotes ever, citation URL on every quoted sentence, no synthetic curves on real-name personas in v1, takedown protocol documented before launch); Tauri IPC payload size (LTTB downsample to ~500 points, binary IPC > 100KB); SQLite WAL + OneDrive corruption (default storage `%LOCALAPPDATA%`, refuse synced folders); methodology YAML schema drift (`schema_version` from file 0001, FROZEN before generator phase, deterministic forward-migrations).

## Implications for Roadmap

### Phase 0: Foundation + Compliance Gates
**Rationale:** Cannot start any vertical slice until Tauri scaffold verified, methodology JSON Schema frozen, disclaimer/demo-only gates in place, and three Tauri 2 compatibility verifications settled. Onboarding wizard ships Tickstory + Dukascopy setup so users can reach Tournament mode with valid data.

### Phase 1: MT4 `.htm` Ingestion Vertical Slice
**Rationale:** Parser is P0. Until it handles 5+ broker locales, *nothing else can be trusted.* Keystone vertical: drop one .htm → see one row in UI with score.
**Exit criterion (non-negotiable):** parser passes against fixtures from ≥ 5 brokers including ≥ 1 EU (decimal-comma) and ≥ 1 with non-Latin column headers. Trade-count validation against header total.

### Phase 2: Methodology Registry + Tournament Scoring (with WFO + Structural Risk Filter)
**Rationale:** Methodology registry is the architectural keystone — schema must freeze before MQL4 generator begins. Walk-forward + structural risk filter must ship in v1 — retrofitting either means re-scoring entire history.
**Exit criterion:** methodology JSON Schema FROZEN, tagged `schema_version: 1`.

### Phase 3: MQL4 EA Generator (with look-ahead lint)
**Rationale:** Depends on frozen methodology schema (Phase 2 exit), proven scoring (Phase 2), proven parser (Phase 1). Look-ahead lint must be built **before** the first generator template.

### Phase 4: Batch Orchestration + Tournament Run + UI Port
**Rationale:** Product becomes demoable when batch generation + ingestion + sorted leaderboard work together. UI port from prototype here because brand is locked.

### Phase 5: Forward-Test on Demo Broker (with Hall of Fame swap-in)
**Rationale:** FT depends on demo-only enforcement which depends on multi-source verification which depends on parser handling demo statement files. HoF swap (synthetic → real backtest curves for the 6 personas) requires the full pipeline working.

### Phase 6: Polish + Final Compliance + Release
**Rationale:** Final QA + Security + Compliance sign-off per non-negotiable standards.

### Phase Ordering Rationale

- **Parser before everything** — no scores without parsed data; 5+ broker fixture rule enforced as exit criterion.
- **Scoring + tournament before generator** — must score one before generating many. WFO + OOS-degradation + structural risk filter must ship in v1.
- **Methodology schema frozen at Phase 2 exit** — keystone consumed by three subsystems; changes after Phase 3 begins force regenerator + scoring rewrites.
- **Generator depends on frozen schema + proven scoring** + look-ahead lint built **before** first template.
- **Batch orchestration + UI port + leaderboard together** — product becomes demoable; brand identity locked.
- **Forward-test before HoF swap-in** — both depend on full pipeline; HoF swap requires real backtest curves.
- **Compliance review is a release gate, not a phase tail.**
- **Vertical slices, not horizontal layers** — six months of horizontal-layer work before integration is the single biggest schedule risk.

### Research Flags

Phases likely needing deeper research (run `/gsd:research-phase`):
- **Phase 0:** Tauri 2 compatibility verification triad (tauri-specta API, sqlx vs tauri-plugin-sql, Tauri 2 dynamic FS scope API); askama vs Tera template-engine decision; non-US compliance research.
- **Phase 1:** Broker fixture acquisition strategy.
- **Phase 2:** Walk-forward window sizing per methodology family; composite-score weight calibration; structural risk filter heuristics.
- **Phase 3:** MetaEditor command-line compile semantics + .log file format across MT4 builds; MQL4 indexing edge cases.
- **Phase 5:** MT4 demo-account verification API surface; broker-name → demo-pattern dictionary; HoF attribution legal review per persona.

Standard patterns (skip `/gsd:research-phase`): Phase 4, Phase 6.

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH | Tauri 2.10.3 + tauri-plugin-sql 2.4.0 verified against official Tauri release feed and docs.rs; serde_norway / RUSTSEC-2025-0068 verified against rustsec.org. MEDIUM-HIGH on charting. MEDIUM on code-signing. |
| Features | HIGH | Competitor matrix corroborated across 7+ products. MEDIUM on differentiator moat strength — single-user commercial validation unproven. |
| Architecture | HIGH | Tauri patterns + sqlx + vertical-slice ordering are widely adopted Tauri 2 conventions. MEDIUM-HIGH on tauri-specta vs taurpc lock-in. Open decision: askama vs Tera. |
| Pitfalls | HIGH | MT4/MQL4 + WFO pitfalls verified across multiple primary sources. MEDIUM on tournament/scoring exploitation. MEDIUM on compliance specifics (US-centric). |

**Overall confidence:** HIGH on technical and architectural surface; MEDIUM on tournament-design exploit defenses and non-US compliance.

### Gaps to Address

- **askama vs Tera template-engine decision** — STACK.md and ARCHITECTURE.md disagree; resolve in Phase 0. **Recommendation:** Tera for runtime flexibility, with snapshot tests in CI providing the safety net.
- **MetaEditor auto-compile EULA review** — invoking `metaeditor.exe /compile` may carry MetaQuotes EULA terms.
- **Non-US jurisdiction compliance** — UK FCA, EU MiFID II, APAC (ASIC, MAS) not covered. Required before any public release outside US.
- **Hall of Fame attribution legal sign-off** — every "inspired-by" persona card needs Compliance + Legal review.
- **Broker fixture acquisition** — 5+ broker .htm fixture suite is Phase 1 hard gate, but acquisition strategy unspecified.
- **Tickstory + Dukascopy onboarding UX depth** — non-skippable wizard for Tournament mode.
- **Forward-test polling cadence + statement-format coverage** — default 5-min interval is starting estimate.
- **Methodology YAML schema versioning forward-migration design** — `schema_version` from file 0001 is committed, but migration mechanism needs design before Phase 2 freeze.

## Sources

### Primary (HIGH confidence — official + verified)
- Tauri 2: https://v2.tauri.app/release/, https://v2.tauri.app/blog/tauri-20/, https://v2.tauri.app/plugin/sql/
- React 19: https://react.dev/blog/2024/12/05/react-19
- Vite 7: https://vite.dev/blog/announcing-vite7
- shadcn/ui Tailwind v4: https://ui.shadcn.com/docs/installation/vite
- sqlx: https://github.com/launchbadge/sqlx
- scraper: https://docs.rs/scraper/latest/scraper/
- RUSTSEC-2025-0068 (serde_yml): https://rustsec.org/advisories/RUSTSEC-2025-0068.html
- MQL4 docs: https://docs.mql4.com/series/iclose, https://docs.mql4.com/runtime/testing
- MT4 Strategy Tester Report (MetaQuotes): https://www.metatrader4.com/en/trading-platform/help/overview/strategy_tester/strategy_tester_report
- WFO: https://en.wikipedia.org/wiki/Walk_forward_optimization, https://www.quantconnect.com/docs/v2/writing-algorithms/optimization/walk-forward-optimization
- Sharpe + tail risk: https://www.quantstart.com/articles/Sharpe-Ratio-for-Algorithmic-Trading-Performance-Measurement/
- Ulcer Index: https://en.wikipedia.org/wiki/Ulcer_index (Peter Martin, 1987)

### Secondary (MEDIUM-HIGH confidence — community + corroborated)
- Tauri vs Electron 2026: https://tech-insider.org/tauri-vs-electron-2026/
- MT4 backtesting science: https://forextester.com/blog/mt4-strategy-tester/, https://forums.babypips.com/t/how-i-get-99-9-modelling-quality-on-mt4/64592
- MQL4 look-ahead: https://www.mql5.com/en/forum/123141
- Competitor products: https://www.fxblue.com/appstore/20/mt4i-desktop, https://www.quantconnect.com/league/, https://strategyquant.com/doc/strategyquant/walk-forward-optimization/
- Lightweight Charts: https://github.com/tradingview/lightweight-charts (Apache-2.0, ~45 KB canvas)
- Tauri SQLite + WAL + OneDrive: https://github.com/tauri-apps/tauri/issues/12416

### Tertiary (MEDIUM-LOW confidence — single source or US-centric)
- US Compliance: https://www.nfa.futures.org/members/member-resources/files/forex-regulatory-guide.html, https://www.finra.org/rules-guidance/notices/08-66
- Cloud-HSM code-signing (Azure Trusted Signing, DigiCert KeyLocker — verify current Tauri integration at Phase 6)
