# Phalanx

## What This Is

Phalanx is a local-first desktop application that runs a continuous tournament between **the Phalanx 100** — an elite roster of trading personas selected from a much larger procedural candidate pool by a qualifier tournament. Each of the 100 produces MT4 Expert Advisors scored on real MT4 Strategy Tester backtests over 10+ years of tick data. The top 3 strategies each season graduate to forward-testing on a demo broker account. The roster itself is a meta-tournament: candidates must pass the full Tournament-mode discipline (IS+OOS, modelling quality ≥ 90%, structural risk filter, OOS-degradation penalty) before earning a slot. Built as a single-user power tool for a serious retail trader who wants to discover disciplined, smooth-equity strategies through mass iteration rather than hand-crafting one EA at a time.

## Core Value

The smoothest equity curve over 10+ years of real backtest data wins — and the system enforces this through real MT4 ingestion, mandatory out-of-sample validation, and a composite scoring formula that penalises chop, drawdown, and overfitting.

## Requirements

### Validated

<!-- Shipped and confirmed valuable. -->

(None yet — ship to validate)

### Active

<!-- Current scope. Building toward these. -->

- [ ] MT4 backtest ingestion pipeline — parse Strategy Tester `.htm` reports across broker locales, extract trades, equity curve, metrics
- [ ] Methodology registry — versioned YAML schema in `methodologies/` folder, loaded at startup, editable in-app without code changes
- [ ] MQL4 EA generator — produces compilable `.mq4` files written directly to `MT4/Experts/`, parameterised by methodology + trader spec
- [ ] Tournament engine — seasons, submission gates, ranking, top-3 selection, season-over-season state transitions
- [ ] Composite scoring — Log R² smoothness + Sharpe + Sortino + Calmar + Ulcer Index + monthly consistency, weighted toward smoothness
- [ ] Lab mode vs Tournament mode — Lab accepts any backtest range; Tournament requires train/validate/out-of-sample split with OOS-degradation penalty
- [ ] Persistent local SQLite store — traders, methodologies, strategies, backtest_runs, trade_log, tournament_seasons, scores; UUID PKs and timestamp columns from day one for v2 sync-readiness
- [ ] Hall of Fame inspired-by personas — Diera Almira, ICT, Rayner Teo, Al Brooks, Tom Hougaard, Ross Cameron with public-source citations and "inspired-by" badges; no fabricated quotes or invented track records
- [ ] Procedural trader pool — Phalanx 100 elite roster selected from 500–1000 procedural candidates via a qualifier tournament that applies the full Tournament-mode gate (IS+OOS, modelling quality, structural risk filter, OOS-degradation). Roster replacement cycles bottom-of-100 traders out at season ends.
- [ ] Tournament + leaderboard UI ported from prototype, with new screens for batch orchestration and walk-forward visualisation
- [ ] Forward-test on demo broker — top-3 strategies attach to a designated demo MT4 account, live equity polled and tracked vs backtest expectation
- [ ] Phalanx visual identity — serif-italic display, gold accents, dark austere palette, military-formation logo, locked from prototype
- [ ] Disclaimers and demo-only enforcement — first-run "not financial advice" gate, demo-only flag enforced in code, no live broker connection in v1

### Out of Scope

<!-- Explicit boundaries. Includes reasoning to prevent re-adding. -->

- Real Claude API calls per trader (each persona invoking Claude to research/code) — deferred to v2; v1 personas reason via deterministic procedural rules
- Real money on live broker — v1 forward-tests on demo only; live execution requires separate compliance pass
- Cloud sync engine — v2; v1 designs schema for sync-readiness (UUID + timestamps + soft-delete) but ships no sync layer
- Multi-user / web platform — v2; v1 is single-user local desktop
- File-watcher automation of MT4 ingestion — v1 is manual export/import; watcher is a clean v2 add-on once parser is hardened
- Custom MQL4 DLL or socket bridge to MT4 — over-engineering for v1
- MQL5 / MetaTrader 5 — focus on MT4 ecosystem first
- In-browser MQL4 VM / synthetic curve simulation — explicitly replaced by real MT4 backtests; no Monte Carlo curves in v1 scoring

## Context

**Background:** A working single-file HTML React prototype already exists, demonstrating 180 procedural traders, the Hall of Fame with 6 inspired-by real traders, a working MQL4 EA generator with 8+ strategy families, and a full tournament/leaderboard UI. The prototype's curves are synthetic Monte Carlo simulations — the v1 rebuild's primary job is to replace synthetic data with real MT4 backtest ingestion, while preserving the UI/UX and brand work.

**Brand:** Phalanx — ancient Greek military formation, ranks of soldiers with shields locked. The thesis: smooth curves are disciplined; spiky curves break formation and die. Visual language is serif-italic display type, gold accents, austere dark palette. Subtitle: "Hold the line. Top 3 take the book." This is locked.

**Domain:** Retail forex / commodity trading on MT4. Methodologies span SMC (Smart Money Concepts), ICT (Inner Circle Trader) Silver Bullet, Malaysian SNR MTF TL (Diera Almira's school), Wyckoff, Turtle/Donchian breakout, Bollinger mean reversion, EMA-ribbon trend following, harmonic patterns, statistical arbitrage, price-action engulfing/pin-bar setups, and gap-and-go momentum.

**Smooth-curve thesis:** Equity smoothness correlates with sustainable trading because drawdowns trigger loss-aversion responses that cause discretionary overrides at the worst moment. Selecting for smoothness is selecting for strategies a human can actually follow without abandoning. This is defended in product copy and enforced by the scoring formula.

**Hall of Fame attribution model:** Real public traders are represented as "inspired-by" personas using only their publicly documented methodology, with citation links to their YouTube channels, books, and blogs. No fabricated quotes. No simulated track records that look like performance claims. The equity curves attached are clearly labelled as "synthetic curve from methodology template," and the v1 build replaces those curves with real backtest results from EAs implementing each persona's documented method.

## Constraints

- **Tech stack — Tauri (Rust + React/Vite)**: Need real file-system access to MT4 folder; Electron's 150MB bundle is overkill; Tauri ships ~10MB and gives native performance for the orchestration loop.
- **Storage — SQLite**: Local-first single-user; SQLite via `tauri-plugin-sql` is the obvious choice; UUID PKs and `created_at`/`updated_at`/`deleted_at` columns from day one to keep v2 cloud-sync migration painless.
- **Broker compatibility**: MT4 `.htm` Strategy Tester reports vary by broker locale (decimal commas in EU, dots in US, different column orderings). Parser must be tested against fixtures from at least 5 brokers before Phase 1 is "done."
- **Demo-only enforcement (v1)**: Code-level check that prevents the forward-test module from connecting to any account flagged as live. Compliance + Legal owns this gate.
- **Out-of-sample mandatory in Tournament mode**: Scoring engine rejects Tournament submissions without explicit IS+OOS split metadata. Lab mode is the escape hatch for ad-hoc experimentation.
- **Methodology registry as the API contract**: Schema for methodology YAML files is frozen and reviewed before MQL4 generator phase begins; changing schema later forces generator rewrite.
- **Brand locked**: No relitigation of Phalanx visual identity, name, or "smooth curves win" thesis. Ports forward as-is from prototype.

## Key Decisions

<!-- Decisions that constrain future work. Add throughout project lifecycle. -->

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Tauri (Rust + React) over Electron | 10MB vs 150MB bundle, native FS access, faster orchestration loop | — Pending |
| SQLite local store with UUID + timestamp columns | Sync-ready foundation without designing the sync engine in v1 | — Pending |
| Methodology registry as versioned YAML in `methodologies/` | Diffable in git, in-app YAML editor avoids code changes per new method | — Pending |
| Real MT4 Strategy Tester as source of truth | Replaces synthetic Monte Carlo curves from prototype; honest evaluation | — Pending |
| Manual MT4 export/import for v1 (no watcher, no DLL bridge) | Smallest viable integration; watcher is clean v2 add-on | — Pending |
| Lab vs Tournament scoring modes | Lab = any backtest; Tournament = mandatory IS+OOS, OOS-degradation penalty | — Pending |
| Forward-test on demo broker only in v1 | Compliance gate; live execution requires separate review | — Pending |
| AI-driven trader agents (real Claude calls) deferred to v2 | Cost + architecture not proven; v1 personas are procedural | — Pending |
| Hall of Fame "inspired-by" attribution model from prototype | Public methodology only, no quotes, citation links — keep as-is | — Pending |
| Phalanx brand and prototype UI/UX ported as-is | Already shipped, validated, on-thesis | — Pending |
| Phalanx 100 elite roster + qualifier-tournament filter | Replaces the flat 180-trader pool from the prototype. "Best of the best make it into the 100" matches the smoothness thesis — only candidates that survive the same discipline as competing strategies earn a slot. | — Pending (added 2026-04-19) |

---
*Last updated: 2026-04-19 after Phalanx 100 elite-roster scope change*
