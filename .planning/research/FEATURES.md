# Feature Research

**Domain:** Algorithmic trading research tool + tournament/leaderboard system + MQL4 EA generator (local-first desktop, single-user power tool)
**Researched:** 2026-04-19
**Confidence:** HIGH for table stakes & competitor comparison; MEDIUM for differentiator moat strength; HIGH for anti-features (clearly defined in PROJECT.md and validated against compliance norms)

---

## Category Context

Phalanx sits at the intersection of three established product categories:

1. **Backtest analyzers** (FXBlue MT4i, Myfxbook, Earnforex Report Analysis) — read MT4 `.htm` reports, compute metrics, visualise curves
2. **Strategy builders / EA generators** (StrategyQuant X, EA Studio, Forex Strategy Builder Pro, EA Wizard, fxDreema, Molanis, EATree) — generate compilable MQL4 from a spec/visual graph
3. **Tournament/leaderboard quant platforms** (QuantConnect Quant League, MQL5 Market signals leaderboard) — rank submitted algorithms over a backtest+OOS window with seasonal cycles

No existing competitor combines all three into a single local-first power tool with a documented "smooth-curve" thesis. That intersection is the moat. Each category individually is mature, so table-stakes expectations are well-defined.

---

## Feature Landscape

### Table Stakes (Users Expect These)

Missing any of these = product feels incomplete and serious quant traders will abandon within the first session.

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| **MT4 `.htm` Strategy Tester ingestion** (real reports, not synthetic) | The core of every backtest analyzer in this category — FXBlue, Earnforex, Myfxbook all parse MT4 HTML reports. Without it, output isn't credible. | HIGH | Locale-variant parsing (decimal commas vs dots, EU vs US column orderings, broker-specific fields). PROJECT.md mandates fixtures from 5+ brokers before "done." `lxml`-style robust HTML parsing required. |
| **Equity curve visualisation** (line chart, drawdown shading, peak-to-trough markers) | Universal across category. The chart IS the product surface for a backtest analyzer. | LOW | Recharts/visx works; nothing exotic. Prototype already ships this. |
| **Composite scoring metrics** (Sharpe, Sortino, Calmar, Max DD, Profit Factor) | Industry-standard table — users compare strategies on these by default. Forex Tester, FXBlue, QuantConnect, MT4 native all expose these. | LOW | Pure math on the trade log; well-documented formulas. |
| **Strategy library / methodology registry** | Every EA generator (StrategyQuant, EA Studio, FSB Pro) ships a library of named strategy templates. Users expect to pick from a list, not start from blank. | MEDIUM | Phalanx differentiator is YAML registry — see Differentiators. The *existence* of a library is table stakes; the YAML editability is the differentiator. |
| **Persistent local storage** (between sessions) | Users will rage-quit if a 4-hour batch run vanishes on app restart. Every desktop competitor persists. | LOW | SQLite via `tauri-plugin-sql` — established pattern. |
| **MQL4 code generation + export to `MT4/Experts/`** | StrategyQuant, EA Studio, FSB Pro all output compilable `.mq4`. If Phalanx generates code that requires manual copying or doesn't compile, users abandon. | HIGH | Template-based codegen is medium; the "writes directly to MT4 folder + survives MetaEditor compile" guarantee is high. Path-discovery + write-permission handling on Windows is the painful part. |
| **Tournament / ranking system** (leaderboard, season concept) | Implied by the product name "Trading Arena." QuantConnect's Quant League is the closest analogue — quarterly seasons, ranked leaderboard, top-N graduation. Without ranking, "Phalanx" is just a backtest viewer. | MEDIUM | Mostly orchestration + queries over the scores table. Already prototyped. |
| **Forward-test on demo broker account** | QuantConnect graduates winners to live paper-trading; FXBlue Live polls account equity. Without forward-test, "real money won't behave like backtest" is the elephant nobody addressed. | HIGH | MT4 file polling (account history `.htm` export, or read terminal data files) — non-trivial. Timing of polls, handling reconnects, reconciling backtest expectation vs live equity divergence. |
| **Disclaimers** ("not financial advice," demo-only enforcement gate) | Compliance baseline — every legitimate retail trading tool has these. Missing them is a compliance liability and a credibility tell. | LOW | First-run modal + persistent footer; demo-only flag enforced in code. |
| **Trade log table with filters** (per-trade entry/exit/profit, sortable, exportable to CSV) | Every backtest analyzer in the category exposes this. It's how users debug "why does my Calmar look weird." | LOW | Already present in prototype. |
| **Drawdown analysis** (max DD, max DD duration, drawdown table) | All competitors expose this; it's the single most-asked-about risk metric for retail traders. | LOW | Pure math on equity curve; already in prototype. |
| **Per-strategy detail view** (parameters, methodology, full backtest history) | Users need to inspect *why* a strategy ranked where it did. Trader Detail view in prototype already covers this. | MEDIUM | Already prototyped; needs to bind to real backtest_runs table. |

### Differentiators (Competitive Advantage)

Where Phalanx wins on positioning. Each one maps to a Core Value claim from PROJECT.md.

| Feature | Value Proposition | Complexity | Notes |
|---------|-------------------|------------|-------|
| **Walk-forward / OOS validation as a hard tournament gate** | StrategyQuant offers WFO as an *optional* feature. Phalanx makes it *mandatory* for Tournament mode (Lab mode is the escape hatch). This is the anti-overfitting moat. Academic consensus (arXiv 2602.10785, Build Alpha, QuantInsti) treats WFO as the only credible validation; bringing it to the front as a *gate* (not a setting) is differentiated positioning. | HIGH | OOS-degradation penalty in the scoring formula is the teeth. Requires train/validate/test split metadata enforced at submission, not just stored. |
| **Composite scoring weighted toward smoothness** (Log R² + Ulcer Index + monthly consistency, not just Sharpe) | Sharpe is the universal default but it can't distinguish "smooth equity rising 8%/yr" from "spiky equity that net-rises 8%/yr with same volatility." Ulcer Index (Peter Martin, 1987) and Log R² of equity-vs-time directly score smoothness. The "smooth-curve thesis" copy + UI is a category-of-one positioning. AlternativeSoft confirms Ulcer/Serenity ratios are emerging in pro circles — Phalanx brings them to retail-quant. | MEDIUM | The math is well-defined; the differentiator is the *weighting* and the product copy that defends "why we don't just use Sharpe." |
| **Hall of Fame "inspired-by" personas with public-source citations** (Diera Almira, ICT, Rayner Teo, Al Brooks, Tom Hougaard, Ross Cameron) | Nothing else in the MT4 EA-generator category has this. Educational hook + brand differentiator. The compliance discipline (no fabricated quotes, no fake track records, citation links to YouTube/books, "synthetic curve from methodology template" labelling) is the *moat* — competitors who fake this get sued or blacklisted. See Compliance Note below. | MEDIUM | Content-heavy more than code-heavy. Prototype already ships 6 personas. The *discipline* (citation registry, "inspired-by" badge enforcement, no-quote rule) is what's defensible. |
| **Methodology registry as user-editable YAML** (no code changes per new method) | StrategyQuant requires GUI clicks per strategy block; EA Studio is a black-box generator. Phalanx ships diffable, git-friendly YAML files in `methodologies/` that users (and AI assistants) can edit directly. This is the "extensibility moat" — power users add their own methodologies without waiting for a release. AutoTrader and several open-source quant frameworks validate the YAML-strategy-config pattern; bringing it to the MT4/MQL4 ecosystem is novel. | HIGH | Schema must be frozen before MQL4 generator phase begins (PROJECT.md constraint). Frozen schema → generator stability → user trust. |
| **Procedural trader personas** (180+ named, archetype-aligned: smooth compounder, volatile, blown-account, etc.) | StrategyQuant generates "Strategy_001"-style anonymous outputs. Phalanx personifies them — gives strategies an *identity* a human can root for, hate, or learn from. This is the "tournament narrative" layer. | MEDIUM | Already prototyped (180 procedural traders). The *archetype assignment logic* (how an archetype binds to a methodology) is the part that needs YAML-registry coupling. |
| **Batch orchestration of 100+ EAs through Strategy Tester** | StrategyQuant has a queue but it's GUI-bound. Phalanx automates: generate N EAs from N (trader × methodology) combinations, write to Experts folder, optionally invoke Strategy Tester via `tester.ini` + portable mode, ingest results back. This is the *throughput moat* — running a 200-EA tournament should take a coffee break, not a weekend. | HIGH | The MT4-Strategy-Tester-as-CLI angle is non-trivial; portable mode + `tester.ini` config + result ingestion. May require investigation in Phase 1. |
| **Tauri (Rust + native WebView) instead of Electron** | Verified 2026 data: Tauri bundles 2–10MB vs Electron 80–200MB; idle memory 30–40MB vs 200–300MB; startup 4× faster. For a power tool that runs alongside MT4 + MetaEditor + browser, the memory budget matters. Native FS access is first-class via `tauri-plugin-fs`. | HIGH | Rust learning curve is the cost. Locked in PROJECT.md constraints. |
| **Lab mode vs Tournament mode separation** | Most backtest tools have one mode and let users foot-gun themselves with overfit results. Phalanx splits: Lab = playground (any backtest, any range, no scoring penalty); Tournament = strict (train/validate/OOS mandatory, OOS-degradation penalty enforced). This is *honest UX about overfitting*, which competitors avoid because it's commercially uncomfortable. | MEDIUM | Mostly enforcement at the submission boundary + scoring engine branch. |
| **Smooth-curve thesis baked into product copy + UI** ("Hold the line. Top 3 take the book." / Phalanx visual identity) | Brand differentiator. Most retail trading tools lean on green-line-go-up imagery. Phalanx commits to a thesis (smoothness > peak return) in the visuals, the metric weighting, and the product copy. This *is* the positioning. | LOW | Already shipped in prototype, locked per PROJECT.md. |
| **Sync-ready schema from day one** (UUID PKs, `created_at`/`updated_at`/`deleted_at` on every table) without shipping a sync engine | Smart deferral. v1 stays single-user/local; v2 cloud sync becomes a migration, not a rewrite. Most local-first tools either ship sync immediately (expensive) or paint themselves into a corner with auto-increment IDs (forced rewrite). | LOW | Schema discipline only — no actual sync code. |

### Anti-Features (Deliberately NOT Built — with Reasoning)

These are features that *seem* good (often requested by users or shipped by competitors) but are actively harmful to the product thesis or to compliance posture.

| Anti-Feature | Why Requested / Why Tempting | Why Problematic | Alternative |
|--------------|------------------------------|-----------------|-------------|
| **Synthetic / Monte Carlo equity curves passed off as real backtests** | The prototype shipped this for demo purposes; it's fast, no MT4 dependency, looks impressive. | This is the *single failure mode the v1 rebuild explicitly exists to kill.* A backtest analyzer whose curves are simulations is a credibility-destroyer the moment a user notices. Conflates "marketing visualisation" with "evidence." Every real competitor (FXBlue, QuantConnect, Forex Tester) parses real broker/tester data. | Real MT4 Strategy Tester ingestion only. Synthetic curves *may* appear in Hall of Fame previews, but only behind a clear "synthetic curve from methodology template — replace with real backtest" badge, and the v1 rebuild replaces them with real backtest results from EAs implementing each persona's documented method. |
| **Live broker connection / real-money execution in v1** | Logical extension of "demo forward-test." Users will ask. Competitors (cTrader, MT4 native) support it. | Compliance / regulatory risk (money transmission, fiduciary, financial advice). A single bug = real user money lost. v1 has no compliance review depth, no insurance, no jurisdiction strategy. PROJECT.md explicitly defers to v2 with "separate compliance pass." | Demo-only enforcement at code level (PROJECT.md constraint). Forward-test polls a designated demo MT4 account. v2 with separate Compliance + Legal review can revisit. |
| **Real Claude API calls per trader** (each persona invokes Claude to research/code) | The "AI traders" framing implies it. Sounds compelling in a demo. v2 roadmap includes it. | Cost is unbounded (180 traders × N API calls/season × seasons = burn rate that may make the product uneconomic for a single-user tool). Architecture isn't proven (rate limits, retries, prompt-stability across model versions). Defers entire v1 milestone if attempted. | v1 personas reason via deterministic procedural rules over the methodology registry. AI-driven traders deferred to v2 once cost and orchestration are proven on a small subset. |
| **File-watcher auto-ingestion of MT4 reports** | Obvious convenience win — drop a `.htm` in a folder, it ingests automatically. | Watcher complexity (debouncing, partial writes, file locks on Windows, permissions, multi-broker subdirs) is a meaningful debugging surface that *adds nothing if the parser itself isn't hardened first*. Risk: shipping a flaky watcher that hides a fragile parser. | Manual export/import in v1. Watcher becomes a clean v2 add-on once the parser is proven against 5+ broker fixtures. PROJECT.md confirms. |
| **Auto-discovery of MT4 install paths without user confirmation** | "Just works" UX appeal — users hate clicking through file pickers. | Writing files into the wrong MT4 instance (multi-broker users have 3-10 installs) silently corrupts their setup. Trust is destroyed instantly. Windows path detection (registry, AppData/Roaming heuristics) is brittle and broker-specific. | Discovery *suggestion* with mandatory user confirm + "remember this path." First-time setup wizard. |
| **Telemetry / analytics that phone home** | Standard SaaS instinct — "we need usage data to improve the product." | Local-first power-tool buyers are the *most telemetry-averse* user segment in software. A serious quant trader sees an outbound HTTP call from a local app and uninstalls. Brand position ("austere, disciplined, your data stays yours") is incompatible with phoning home. Also a compliance liability (what counts as "personal financial data"?). | Zero telemetry in v1. If feedback is needed, in-app "send report to clipboard" flow with explicit user copy-paste. |
| **Custom DLL / socket bridge to MT4 terminal** (instead of file-based integration) | Theoretically faster, more "real-time," more impressive technically. | Massive over-engineering for v1. Requires C++ DLL distribution, broker-specific testing, MT4 terminal version compatibility, and 32-bit DLL pain on modern Windows. Adds an attack surface for antivirus false positives. PROJECT.md confirms over-engineering. | File-based integration: write `.mq4` to Experts folder, read `.htm` from Tester folder. Slow but bulletproof. |
| **MT5 / MetaTrader 5 support** | MetaQuotes is pushing MT5; some new brokers MT5-only. | MT5's MQL5 language is meaningfully different from MQL4 (object-oriented event handlers, different `OrderSend` semantics). Doubles the codegen surface area for v1. Diera Almira / ICT / target methodology base is overwhelmingly MT4. | MT4 only in v1. MT5 is a v2+ consideration after the MT4 surface is hardened. |
| **In-app full-screen TradingView-style charting with drawing tools** | Users from manual-trading backgrounds will request it. Forex Tester ships it. | Phalanx is a *backtest evaluation* tool, not a charting platform. Building a charting library competing with TradingView is a multi-year sub-project that adds nothing to the smooth-curve thesis. | Equity curves only. Per-trade entry/exit shown on the trade log table. If a user wants chart-level analysis, they have MT4 next door. |
| **Marketplace / paid strategy distribution** | MQL5 Market exists; obvious revenue angle. | v1 is a single-user tool. Marketplace requires multi-user identity, payment processing, IP licensing, dispute resolution, fraud prevention. Out of scope. Also creates compliance overhang ("am I selling investment products?"). | v1 ships as single-user power tool. Methodology YAMLs are git-shareable (community can DIY). Marketplace is a v2+ business decision. |
| **"AI signal recommendations" overlaid on the chart** ("Buy here", "Stop loss here") | Trendy. Sells well in marketing. | Phalanx is a *strategy research* tool, not a signal service. Signal recommendations are a different product category with different (much heavier) compliance posture. Conflicts with "no financial advice" disclaimer. | The product's output IS the strategy itself (as MQL4 EA). The user runs the EA in MT4. No advisory layer. |

---

## Compliance Note: Hall of Fame Attribution Model (Differentiator + Risk)

The Hall of Fame "inspired-by" model (real public traders represented via documented methodology + citation links) is a *differentiator* but only as long as the discipline holds. Failure modes:

- **Fabricated quotes** ("Al Brooks once said...") → defamation / passing-off risk → kill the moat
- **Simulated track records that look like performance claims** (especially if shown without "synthetic" badging) → securities-advertising violation in many jurisdictions
- **Using copyrighted images / logos** of real traders → IP exposure
- **Implying endorsement** → false-association tort

PROJECT.md already encodes the discipline (publicly documented methodology only, citation links, "inspired-by" badge, "synthetic curve from methodology template" labelling, replaced with real backtests in v1). Compliance + Legal must sign off on the citation/attribution patterns *before* the Hall of Fame ports forward — not after. This is treated as a Phase 0 gate by Compliance & Legal Specialist per PROJECT.md non-negotiable standards.

---

## Competitor Feature Comparison

| Feature | MT4 Native Tester | StrategyQuant X | EA Studio | FXBlue MT4i | QuantConnect | Forex Tester 5 | **Phalanx (target)** |
|---------|-------------------|-----------------|-----------|-------------|--------------|----------------|----------------------|
| MT4 backtest ingestion | N/A (built-in) | Yes (own engine) | Yes (own engine) | **Yes (HTML parse)** | No (own LEAN) | Yes (own engine) | **Yes (HTML parse, 5+ brokers)** |
| MQL4 EA codegen | N/A | **Yes** (visual) | **Yes** (visual) | No | No | No | **Yes** (YAML registry → template) |
| Walk-forward OOS | No | Optional | Optional | No | Required (Quant League) | No | **Mandatory in Tournament mode** |
| Tournament/leaderboard | No | No | No | No (analyzer only) | **Yes** (Quant League, quarterly) | No | **Yes** (seasons, top-3 graduate) |
| Forward-test (demo) | Manual | No | No | **Yes** (Live polling) | **Yes** (paper trading) | No | **Yes** (demo MT4 polling) |
| Local-first / no cloud | Yes | Yes | Yes (cloud opt-in) | Mixed | **No** (cloud-only) | Yes | **Yes (Tauri local)** |
| Bundle size | ~50MB (terminal) | ~500MB | ~200MB | ~80MB | N/A (web) | ~400MB | **~10MB (Tauri target)** |
| Smoothness-weighted scoring | Sharpe only | Sharpe + DD | Sharpe + DD | Sharpe + Sortino + Calmar | Sharpe + Calmar | Basic | **Log R² + Ulcer + Sharpe + Sortino + Calmar + monthly consistency** |
| Methodology registry (user-editable) | No | GUI blocks | GUI blocks | No | Code (Python/C#) | No | **YAML files in `methodologies/`** |
| Trader personas / narrative | No | No | No | No | No | No | **180 procedural + 6 inspired-by HoF** |
| "Inspired-by" educational layer | No | No | No | No | No | No | **Yes (cited public methodology)** |
| Telemetry-free | Yes | Mixed | Mixed | Mixed | No | Mixed | **Yes (zero telemetry)** |

**Reading the matrix:** Phalanx's unique cell-combinations (mandatory WFO + smoothness-weighted scoring + YAML methodology registry + persona narrative + Tauri local-first) is the moat. No competitor combines more than 2-3 of these.

---

## Feature Dependencies

```
                         ┌──────────────────────────┐
                         │  MT4 .htm parser (P0)    │  ← foundation; everything depends on it
                         └────────────┬─────────────┘
                                      │
                    ┌─────────────────┼─────────────────────────────┐
                    ▼                 ▼                             ▼
        ┌──────────────────┐  ┌──────────────────┐    ┌────────────────────────────┐
        │ Equity curve viz │  │ Composite scoring │    │ SQLite persistence          │
        │ (Lab mode show)  │  │ (metrics math)    │    │ (backtest_runs, trade_log)  │
        └─────────┬────────┘  └────────┬──────────┘    └─────────────┬──────────────┘
                  │                    │                             │
                  └────────────────────┴──────────────┬──────────────┘
                                                     ▼
                                       ┌──────────────────────────────┐
                                       │ Methodology registry (YAML)  │
                                       │ — schema frozen before gen   │
                                       └─────────────┬────────────────┘
                                                     ▼
                                       ┌──────────────────────────────┐
                                       │ MQL4 EA generator (template) │
                                       │ → writes to MT4/Experts/     │
                                       └─────────────┬────────────────┘
                                                     ▼
                                       ┌──────────────────────────────┐
                                       │ Batch orchestration loop      │
                                       │ (gen N EAs → run Tester → ingest)│
                                       └─────────────┬────────────────┘
                                                     ▼
                                       ┌──────────────────────────────┐
                                       │ Tournament engine + scoring   │
                                       │ (seasons, OOS gate, top-3)    │
                                       └─────────────┬────────────────┘
                                                     ▼
                                       ┌──────────────────────────────┐
                                       │ Leaderboard + Hall of Fame UI │
                                       └─────────────┬────────────────┘
                                                     ▼
                                       ┌──────────────────────────────┐
                                       │ Forward-test on demo broker   │
                                       │ (top-3 graduate, equity poll) │
                                       └──────────────────────────────┘

Cross-cutting (no in-degree):
  Disclaimers + demo-only enforcement (Phase 0 gate, blocks all UI launches)
  Brand / visual identity (locked from prototype)
  Tauri shell + Rust backend (foundation)
```

### Dependency Notes

- **MT4 `.htm` parser is P0** — every downstream feature (scoring, leaderboard, tournament, forward-test divergence calc) reads from the trade log it produces. Until the parser handles 5+ broker locales, *nothing else can be trusted.* This is why Phase 1 must own parser hardening with broker fixtures.
- **Methodology registry schema must freeze before MQL4 generator phase begins** (PROJECT.md constraint). If schema changes mid-generator, the codegen templates have to rewrite. This is a hard ordering constraint.
- **Composite scoring depends on equity curve being real** — Sharpe/Sortino/Ulcer/Log R² over a synthetic curve is meaningless theatre. Anti-feature: synthetic curves in scoring path. Lab mode without scoring is fine; scoring without real backtest data is the failure mode v1 exists to kill.
- **Tournament mode enforces train/validate/OOS split metadata at the submission boundary**, not at scoring time. Bad split → reject submission, not "score it anyway with a warning." Differentiator only works if it's enforced.
- **Forward-test depends on demo-only enforcement** being shipped first. Compliance gate — code-level check that prevents the forward-test module from connecting to any account flagged as live. Owned by Compliance + Legal per PROJECT.md.
- **Hall of Fame ports forward last** because the v1 swap (synthetic curves → real backtests for the 6 inspired-by personas) requires the full pipeline working: parser + methodology registry + EA generator + Strategy Tester orchestration + scoring. Until then, ship the existing prototype HoF as-is with synthetic-curve badges intact.
- **Brand / visual identity is locked** — no dependency on anything else. UI components port forward from prototype.

---

## MVP Definition

### Launch With (v1)

Minimum viable product — what's needed to validate the smooth-curve thesis with real evidence.

- [ ] **MT4 `.htm` Strategy Tester ingestion** — parser tested against fixtures from 5+ brokers, handles locale variants (decimal commas vs dots, column ordering)
- [ ] **SQLite persistent store** — UUID PKs + timestamps + soft-delete columns from day one for v2 sync-readiness; tables: traders, methodologies, strategies, backtest_runs, trade_log, tournament_seasons, scores
- [ ] **Methodology registry (YAML)** — schema frozen, in-app editor, hot-reload at startup, ports the prototype's 8+ strategy families
- [ ] **MQL4 EA generator** — produces compilable `.mq4` from (trader × methodology) spec, writes to user-confirmed MT4 Experts folder
- [ ] **Composite scoring engine** — Log R² smoothness + Sharpe + Sortino + Calmar + Ulcer Index + monthly consistency, weighted toward smoothness
- [ ] **Lab mode vs Tournament mode separation** — Lab accepts any range; Tournament requires IS+OOS split metadata, OOS-degradation penalty enforced
- [ ] **Tournament engine** — seasons, ranking, top-3 selection, season-over-season state transitions
- [ ] **Procedural trader pool** — port the 180-trader generator from prototype with archetype-aligned methodology assignment binding to YAML registry
- [ ] **Hall of Fame inspired-by personas** — 6 personas (Diera Almira, ICT, Rayner Teo, Al Brooks, Tom Hougaard, Ross Cameron), with public-source citation links and "inspired-by" badges; equity curves swapped from synthetic to real backtests run through the pipeline
- [ ] **Forward-test on demo broker** — top-3 strategies attach to designated demo MT4 account, equity polled, divergence vs backtest expectation tracked
- [ ] **Phalanx visual identity + UI port** from prototype (brand locked)
- [ ] **Disclaimers + demo-only enforcement** — first-run "not financial advice" gate, code-level demo-only flag check
- [ ] **Batch orchestration of 100+ EAs through Strategy Tester** — generate N EAs, optionally invoke Tester via portable mode + `tester.ini`, ingest results back

### Add After Validation (v1.x)

Features to add once the core loop produces credible smooth-curve winners.

- [ ] **File-watcher auto-ingestion** — once parser is hardened against 5+ brokers and zero parser bugs reported for 4 weeks, add the watcher
- [ ] **Strategy comparison view** (overlay 2-5 equity curves) — frequently requested in FXBlue community; cheap once persistence is solid
- [ ] **Per-broker results profiles** (same strategy, different broker spread/slippage) — natural extension once multi-broker fixtures are validated
- [ ] **Export reports to PDF / shareable HTML** — once trade log + scoring is trusted; for the trader to review on tablet / share with peers
- [ ] **Methodology version diffing** (YAML registry → git-style diff in-app) — enabled by YAML-as-source-of-truth from day one

### Future Consideration (v2+)

Features deferred until product-market fit + compliance review.

- [ ] **AI-driven trader agents** (real Claude API calls per persona) — defer until cost economics + orchestration are proven on a 5-trader subset
- [ ] **Cloud sync engine** — schema is sync-ready in v1; v2 builds the sync layer (CRDT or last-write-wins on UUID + updated_at)
- [ ] **Multi-user / web platform** — requires identity, auth, hosting, payment, support — fundamentally different product
- [ ] **Live broker connection / real money** — separate Compliance + Legal pass; jurisdiction strategy required
- [ ] **MT5 / MetaQuotes 5 support** — MQL5 codegen track is meaningfully different from MQL4
- [ ] **Custom MQL4 DLL / socket bridge to MT4** — only if file-based integration becomes a measured throughput bottleneck
- [ ] **Marketplace / paid methodology distribution** — different business model; requires compliance pass on "selling investment products"
- [ ] **Mobile companion app** — view leaderboard / equity curves on phone

---

## Feature Prioritization Matrix

| Feature | User Value | Implementation Cost | Priority |
|---------|------------|---------------------|----------|
| MT4 `.htm` parser (5+ brokers) | HIGH | HIGH | **P1** |
| SQLite store w/ sync-ready schema | HIGH | LOW | **P1** |
| Methodology registry (YAML, frozen schema) | HIGH | MEDIUM | **P1** |
| MQL4 EA generator → Experts folder | HIGH | HIGH | **P1** |
| Composite scoring (Log R² + Ulcer + Sharpe + Sortino + Calmar) | HIGH | MEDIUM | **P1** |
| Lab mode vs Tournament mode separation | HIGH | MEDIUM | **P1** |
| Tournament engine (seasons, top-3 graduate) | HIGH | MEDIUM | **P1** |
| Procedural trader pool (180+) | MEDIUM | MEDIUM | **P1** (port from prototype) |
| Hall of Fame inspired-by personas | MEDIUM | MEDIUM | **P1** (port + swap synthetic→real) |
| Forward-test on demo broker | HIGH | HIGH | **P1** |
| Phalanx visual identity / UI | HIGH | LOW | **P1** (port from prototype) |
| Disclaimers + demo-only enforcement | HIGH (compliance) | LOW | **P1** (Phase 0 gate) |
| Batch orchestration of 100+ EAs | HIGH | HIGH | **P1** |
| File-watcher auto-ingestion | MEDIUM | MEDIUM | **P2** (after parser hardened) |
| Strategy comparison overlay | MEDIUM | LOW | **P2** |
| Per-broker results profiles | MEDIUM | LOW | **P2** |
| Export reports (PDF/HTML) | MEDIUM | LOW | **P2** |
| Methodology version diffing | LOW-MEDIUM | LOW | **P2** |
| AI-driven trader agents | HIGH (eventually) | HIGH | **P3** (v2) |
| Cloud sync engine | MEDIUM | HIGH | **P3** (v2) |
| Multi-user / web | LOW (single-user thesis) | HIGH | **P3** (v2+) |
| Live broker connection | HIGH (eventually) | HIGH (compliance) | **P3** (v2+) |
| MT5 support | LOW (target market is MT4) | HIGH | **P3** (v2+) |
| Marketplace | LOW (single-user thesis) | HIGH | **P3** (v2+) |

**Priority key:**
- **P1**: Must have for v1 launch — defines the validated thesis
- **P2**: Should have, add after v1 launch + first real backtests prove the parser + scoring
- **P3**: Defer to v2+ until single-user power-tool thesis is validated

---

## Sources

### Verified Competitor Products
- [MT4 Strategy Tester Report (MetaQuotes)](https://www.metatrader4.com/en/trading-platform/help/overview/strategy_tester/strategy_tester_report) — HIGH confidence, official docs
- [FXBlue MT4i Desktop](https://www.fxblue.com/appstore/20/mt4i-desktop) — HIGH confidence, official product page (institutional-quality MT4 analysis, Sharpe ratios, Monte Carlo projections, equity calc)
- [FXBlue Trading Simulator](https://www.fxblue.com/tools-for-download/fx-blue-trading-simulator) — HIGH confidence
- [QuantConnect Quant League](https://www.quantconnect.com/league/) — HIGH confidence, official tournament docs
- [QuantConnect Quant League documentation](https://www.quantconnect.com/docs/v2/cloud-platform/community/quant-league) — HIGH confidence (5-year backtest + OOS reconciliation requirement, top-20 leaderboard)
- [StrategyQuant Walk-Forward Optimization docs](https://strategyquant.com/doc/strategyquant/walk-forward-optimization/) — HIGH confidence
- [StrategyQuant EA Wizard / MQL4 codegen overview](https://strategyquant.com/blog/how-to-use-custom-mql4-codes-in-ea-wizard/) — MEDIUM confidence (vendor blog)
- [Forex Tester 5 review (2026)](https://itbfx.com/forex/forex-tester-review/) — MEDIUM confidence (third-party review)
- [Earnforex Report Analysis Tool](https://www.earnforex.com/report-analysis/) — HIGH confidence (live tool that parses MT4 `.htm`)

### Validated Metrics & Methodology
- [Ulcer Index — Wikipedia](https://en.wikipedia.org/wiki/Ulcer_index) — HIGH confidence (Peter Martin, 1987)
- [Ulcer Performance Index — AlternativeSoft](https://www.alternativesoft.com/ulcer-index-and-serenity-ratio-can-they-help-to-select-better-performers.html) — MEDIUM confidence (vendor research, but cites primary literature)
- [Walk-Forward Optimization — Wikipedia](https://en.wikipedia.org/wiki/Walk_forward_optimization) — HIGH confidence
- [arXiv 2602.10785 — Walk-forward double-OOS technique](https://arxiv.org/abs/2602.10785) — HIGH confidence (peer-reviewed, 2026)
- [QuantInsti — Walk-Forward Optimization explainer](https://blog.quantinsti.com/walk-forward-optimization-introduction/) — MEDIUM confidence (industry educator)
- [QuantifiedStrategies — Trading Performance Metrics](https://www.quantifiedstrategies.com/trading-performance/) — MEDIUM confidence

### Tech Stack Validation (feeds STACK.md)
- [Tauri vs Electron 2026 bundle/memory comparison](https://www.pkgpulse.com/blog/electron-vs-tauri-2026) — MEDIUM-HIGH confidence (multiple sources agree on 25× bundle reduction)
- [Tauri vs Electron — DoltHub Engineering 2025-11](https://www.dolthub.com/blog/2025-11-13-electron-vs-tauri/) — HIGH confidence (engineering team writeup)

### YAML Strategy-Config Pattern Precedent
- [AutoTrader strategy YAML configuration](https://autotrader.readthedocs.io/en/latest/userfiles/strategy-configuration.html) — HIGH confidence (open-source quant framework)

### Sources Searched But Not Cited
- MQL5 community forums (mql5.com) — primarily user discussions; not authoritative for product positioning
- Various EA-builder vendor pages (fxDreema, EATree, Molanis) — confirmed presence as competitors, not differentiators

---

*Feature research for: Phalanx — local-first MT4 trading-strategy tournament + MQL4 EA generator*
*Researched: 2026-04-19*
