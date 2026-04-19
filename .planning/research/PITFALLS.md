# Pitfalls Research

**Domain:** Local-first desktop trading-strategy tournament platform with real MT4 ingestion, MQL4 EA generation, composite smoothness scoring, demo-only forward testing
**Researched:** 2026-04-19
**Confidence:** HIGH on backtesting-science, MQL4, and Tauri pitfalls (multiple verified sources). MEDIUM on tournament/scoring exploitation (extrapolated from quant-finance literature). MEDIUM on compliance specifics (US-centric sources; non-US jurisdictions need separate research).

---

## Critical Pitfalls

These are the failure modes that, if not addressed, will either (a) silently invalidate every score the system produces or (b) expose the user to legal/financial harm. Anti-knowledge: prevention here is more valuable than any new feature.

---

### Pitfall 1: Synthetic-tick backtests masquerading as real performance (the 25% modelling-quality trap)

**What goes wrong:**
MT4 Strategy Tester in default "Every tick" mode generates synthetic intra-bar ticks by interpolating OHLC values when real tick data is absent. Modelling quality drops to ~25% on M1 data and as low as 0% on higher timeframes. Backtest results look polished but are fiction — the simulated price path never existed. Strategies that "scalp the spread" or rely on intra-bar precision will report fantasy P&L. Phalanx's entire value proposition collapses if it ranks strategies on synthetic-tick noise.

**Why it happens:**
MT4 ships with poor-quality M1 data and no real tick history. Achieving 99% modelling quality requires importing tick data from Dukascopy via Tickstory or Birt's Tick Data Suite — an external multi-step process. Users (and naive ingestion pipelines) see a green "Modelling quality: 90%" indicator and assume the test is sound; they don't realise 90% means "MT4 made up most of the ticks." The Phalanx ingestion pipeline could happily slurp up these reports and rank them, never knowing the underlying data is junk.

**How to avoid:**
1. Parser MUST extract the `Modeling quality` field from the .htm header and store it in `backtest_runs`.
2. Tournament mode MUST reject any submission with modelling quality < 99% (or 90% as a softer floor, configurable per methodology). Lab mode shows the value but doesn't gate.
3. Onboarding has a dedicated "Tick Data Setup" wizard that walks the user through Tickstory + Dukascopy import before they run their first Tournament backtest. This is non-skippable for Tournament mode.
4. Score display must include a `quality_warning` badge for any run below the threshold.
5. Document the exact `period_converter.mq4` workflow and the `tickdata` folder structure expected.

**Warning signs:**
- Backtest equity curves are unrealistically smooth at intraday timeframes
- Spread-sensitive strategies (scalping, grid) show identical results across brokers with different spreads
- "Mismatched chart errors" count > 0 in the report (visible in MT4 journal)
- Modelling quality field is empty, missing, or below 90% in parsed reports

**Phase to address:**
Phase 1 (MT4 ingestion) extracts and stores the field. Phase 2 (Tournament engine) enforces the gate. Phase 0 (Onboarding) ships the tick-data setup wizard. **This is a Phase 1 blocker — without it, every downstream score is suspect.**

Sources: [MT4 Strategy Tester errors](https://forextester.com/blog/mt4-strategy-tester/), [Tick Data Suite docs](https://eareview.net/tick-data-suite), [99.9% modelling quality guide](https://forums.babypips.com/t/how-i-get-99-9-modelling-quality-on-mt4/64592), [BabyPips: Need reliable tick data](https://forums.babypips.com/t/need-reliable-source-for-tick-data-for-testing-ea-using-mt4-strategy-tester/106639)

---

### Pitfall 2: Look-ahead bias in MQL4 generator (Close[0] / iClose with shift=0)

**What goes wrong:**
MQL4 indexes the current forming bar at index 0. `Close[0]`, `iClose(NULL, 0, 0)`, and `Bid` reference a bar that hasn't closed yet. In live trading these values jitter every tick. In backtest they're frozen at the simulated tick — but if the EA references `Close[0]` to enter at the close of "the current bar," it's effectively looking at the future relative to the bar's open. Multi-timeframe access (`iClose(NULL, PERIOD_H1, 0)` from an M5 EA) is even worse: the higher-TF bar hasn't formed yet, so the EA gets a value that won't be known for an hour. Indicators called from the EA can look further into the future when they aggregate higher-TF data internally. Result: backtests look spectacular, forward tests die.

**Why it happens:**
MQL4 documentation is sparse about indexing semantics. Most tutorials use `Close[0]` casually. The Strategy Tester does not warn about look-ahead — it just runs the EA and reports profit. Procedural generation of EAs from methodology templates makes it easy to encode this bias once and replicate it across hundreds of strategies, contaminating the entire tournament.

**How to avoid:**
1. **Generator template lint pass:** Before writing any `.mq4` to `MT4/Experts/`, run a regex/AST lint that flags `Close[0]`, `Open[0]`, `iClose(.., 0)`, `iOpen(.., 0)`, `Bid`, `Ask` used inside signal-generation logic. Allow them only in execution code (order placement) where they represent the actual fill price.
2. **Mandatory shift=1 convention** in templates: signal logic uses `Close[1]` (last closed bar), entries use `Bid`/`Ask`. Document this as a non-negotiable contract in `methodologies/_schema.md`.
3. **Multi-TF guard:** any `iClose(symbol, higher_TF, shift)` call must use `shift >= 1`, AND must use `iBarShift` to find the correct closed bar at the current tester time — never `0`.
4. **Forward-test divergence canary:** if a strategy's forward-test equity diverges > 30% from backtest in the first 4 weeks, flag as suspected look-ahead and freeze the strategy from tournament promotion.
5. Custom indicators called from EA: do not allow them in v1. Inline the indicator math into the EA generator itself. (External indicators "break out of the backtesting sandbox" — verified against community reports.)

**Warning signs:**
- Backtest win rate > 75% on price-action strategies (real edge is rarely > 60%)
- Backtest Sharpe > 4 (institutional quants brag about Sharpe 2)
- Profit factor > 5 over 1000+ trades
- Forward-test (demo) equity diverges from backtest projection in week one
- Strategy "knows" reversals — entries land at exact swing highs/lows

**Phase to address:**
Phase 3 (MQL4 generator) — the lint pass and template convention live here. Phase 4 (Tournament engine) — the divergence canary fires here. **Build the lint BEFORE writing the first generator template.**

Sources: [iClose() backtest vs forward](https://www.mql5.com/en/forum/123141), [Multi-TF look-ahead in indicators](https://www.mql5.com/en/forum/160159), [Backtesting with Open[0]/Close[0]](https://www.mql5.com/en/forum/117460), [iClose docs](https://docs.mql4.com/series/iclose)

---

### Pitfall 3: Overfitting via in-sample-only optimization (the tournament becomes a curve-fitting contest)

**What goes wrong:**
With hundreds of procedural traders × dozens of methodologies × parameter optimisation, the system will inevitably surface strategies that look perfect on the training period and collapse on unseen data. This is mathematically guaranteed — given enough random parameter combinations, some will fit historical noise. If the tournament ranks on in-sample backtest only, the "winner" is statistical artifact, the user trades it on demo, watches it die, loses trust in the entire platform.

**Why it happens:**
Walk-forward analysis is computationally expensive (multiple optimisation rounds per strategy) and conceptually harder to explain than "smoothest curve wins." It's easy to defer ("we'll add it in v2") and impossible to retrofit cleanly. The composite scoring formula (Log R² + Sharpe + Sortino + Calmar + Ulcer) is *itself* susceptible to over-optimisation — strategies can be tuned to look good on those specific metrics while breaking down on others.

**How to avoid:**
1. **Tournament mode rejects any submission without explicit IS / OOS / forward split metadata.** Already in PROJECT.md as a constraint — enforce it in code at the scoring engine boundary, not just in UI.
2. **Mandatory OOS-degradation penalty:** score formula = `IS_score * (1 - degradation_penalty)` where `degradation_penalty = max(0, (IS_metric - OOS_metric) / IS_metric)`. A strategy that's 80% in-sample but 20% out-of-sample gets crushed in ranking.
3. **Walk-forward windows from day one:** rolling 12-month train / 3-month test, stepped quarterly across the 10-year window. Strategy must show positive expectancy in ≥ 70% of OOS windows to qualify for top-3.
4. **Parameter sensitivity check:** for any parameter the user/methodology optimises, score the strategy at ±10%, ±20% of the optimal value. If performance collapses, flag as fragile (steep peak vs flat plateau — verified best practice).
5. **Hard cap on parameter count per strategy** (e.g. ≤ 5 free parameters). Each additional parameter exponentially increases overfitting risk.
6. **Meta-overfitting guard:** lock the tournament scoring formula version per season. Don't let users (or yourself) tune the score weights AFTER seeing results.

**Warning signs:**
- IS Sharpe > 2× OOS Sharpe consistently across the leaderboard
- Top-3 from season N rank below median in season N+1
- Parameter optimisation produces a single sharp peak rather than a flat plateau
- Forward-test results lag backtest projection by > 50% within first month
- The same strategy "wins" only when its parameters are tuned to a specific market regime

**Phase to address:**
Phase 2 (Tournament engine + scoring) is the gate. Phase 5 (Forward-test) provides the validation feedback loop. **Walk-forward must be in v1 — retrofitting it later means re-scoring the entire history.**

Sources: [Walk-Forward Analysis production guide](https://medium.com/@NFS303/walk-forward-analysis-a-production-ready-comparison-of-three-validation-approaches-69cd25fc9fc7), [Walk-forward optimization Wikipedia](https://en.wikipedia.org/wiki/Walk_forward_optimization), [Unger Academy: doing it wrong](https://ungeracademy.com/posts/how-to-use-walk-forward-analysis-you-may-be-doing-it-wrong), [LuxAlgo: overfitting](https://www.luxalgo.com/blog/what-is-overfitting-in-trading-strategies/), [QuantConnect WFO docs](https://www.quantconnect.com/docs/v2/writing-algorithms/optimization/walk-forward-optimization)

---

### Pitfall 4: Smoothness metric exploited by hidden-tail-risk strategies (martingale, grid, option-write equivalents)

**What goes wrong:**
The Phalanx thesis is "smooth curves win." But the smoothest equity curves in the world come from strategies that hide tail risk: martingale doublers (smooth gains until one trade wipes the account), grid traders (smooth profit accumulation followed by margin call when grid spans break), option-style premium harvesting equivalents (selling volatility — looks like a savings account until it doesn't). Sharpe ratio and Log R² are mathematically blind to tail risk because they assume Gaussian-ish distributions; real strategy returns have fat tails. A martingale EA could top the Phalanx leaderboard for an entire season, then blow the demo account in week 14 of forward-testing. User trust evaporates and the "smooth curves win" thesis gets discredited by its own scoring system.

**Why it happens:**
Sharpe and other ratio-based metrics measure the *measured* volatility, not the *latent* volatility. A strategy with rare catastrophic losses just hasn't experienced one yet in the test period. Quant-finance literature explicitly warns: "the smoother the returns, the more likely the strategy is hiding something dangerous." Yet the Phalanx scoring formula (Log R² + Sharpe + Sortino + Calmar + Ulcer Index + monthly consistency) weights toward smoothness — exactly the surface that hides this risk.

**How to avoid:**
1. **Add a structural risk filter that runs BEFORE scoring:** reject (don't score) any strategy where:
   - Position sizing scales up after losses (martingale detector — inspect the generated MQL4 for position-size-as-function-of-prior-loss patterns)
   - Open position count grows unboundedly (grid detector — count concurrent open trades; cap at methodology-declared max)
   - Average winning trade < 0.3× average losing trade (asymmetric payoff in wrong direction is a tail-risk signature)
2. **Worst-case stress metrics in the score:** include `max_consecutive_losses`, `largest_single_loss_as_pct_of_account`, `worst_month_return`. Weight them. A strategy with 50 small wins and 1 catastrophic loss should rank below a strategy with 30 wins and 5 small losses.
3. **Tail risk explicit penalty:** `tail_penalty = max(loss_streak * largest_drawdown_pct)`. Subtract from composite score.
4. **Mandatory minimum trade count** for ranking eligibility (e.g. 200 trades). Strategies that "win" with 12 trades can't be statistically distinguished from luck.
5. **Forward-test confirmation gate:** even after winning a season, a strategy doesn't graduate to "Hall of Performance" until it survives N weeks of forward-test without violating the structural risk filter live.

**Warning signs:**
- A leaderboard winner has a near-perfect Log R² but its trade-list shows lot-size escalation
- Equity curve has long flat periods punctuated by single large jumps (grid-style)
- Maximum drawdown is < 2% but worst single trade is > 5% (mismatch)
- Strategy has 99% win rate (real edges in retail forex top out around 60-70%)

**Phase to address:**
Phase 2 (Tournament engine + scoring) — structural risk filter and tail penalty go in the score formula. Phase 3 (MQL4 generator) — refuse to generate martingale/grid templates unless explicitly flagged in the methodology YAML and ranked separately. Phase 5 (Forward-test) — survival gate.

Sources: [QuantStart: Sharpe limitations with tail risk](https://www.quantstart.com/articles/Sharpe-Ratio-for-Algorithmic-Trading-Performance-Measurement/), [Sharpe ratio Wikipedia](https://en.wikipedia.org/wiki/Sharpe_ratio), [Breaking Alpha: Sharpe selection](https://breakingalpha.io/insights/understanding-sharpe-ratios-selecting-trading-algorithms)

---

### Pitfall 5: Spread, slippage, commission ignored — backtest equity is fiction

**What goes wrong:**
MT4's default Strategy Tester uses fixed spread (often the broker's default, which may not reflect news/weekend/Asian-session widening), zero slippage, and zero commission unless the user manually configures them. Many strategies are profitable only when these costs are zero. A scalping EA with 0.5-pip edge per trade is a guaranteed loser at 0.8-pip realistic spread. Phalanx ranking on raw backtest output rewards spread-blind strategies that will lose money instantly when forward-tested on a real demo broker that *does* charge commission and *does* have variable spread.

**Why it happens:**
MT4's interface makes it trivial to leave spread on default and not enable variable-spread mode. Commission isn't even a Strategy Tester field by default — you have to encode it into the EA itself. Slippage requires Tick Data Suite or equivalent. Most retail traders never configure these and never know their backtests are unrealistic.

**How to avoid:**
1. **Parser extracts the `Spread` field from the report header** and stores it. Tournament mode rejects runs with spread = 0 or below the symbol's documented average spread.
2. **Methodology YAML must declare expected execution conditions:** `min_spread_pips`, `commission_per_lot`, `slippage_pips`. Generated EAs include those values as input parameters.
3. **Generated EAs use realistic spread modeling:** wrap entry/exit prices with `current_spread = Ask - Bid`, reject signals where `current_spread > methodology.max_acceptable_spread`.
4. **Commission injected at score time** if not in raw report: `adjusted_pnl = raw_pnl - (trade_count * commission_per_lot * lots)`. Use the broker-profile commission lookup, not a hardcoded number.
5. **Variable spread mandatory for Tournament mode** (Tick Data Suite enables this). Lab mode allows fixed spread for quick exploration but warns clearly.
6. **Slippage simulation:** worst-case slippage of 1-2 pips on stop orders during news, configurable per methodology.

**Warning signs:**
- Strategy is profitable in backtest with spread=0 but losing with spread=1
- Average trade duration < 5 minutes AND average trade profit < 5 pips (spread-sensitive scalping)
- Backtest report `Spread` field is empty or shows the symbol's tightest-ever spread
- Forward-test trade results are systematically 0.5-2 pips worse than backtest

**Phase to address:**
Phase 1 (MT4 ingestion) extracts spread/commission from reports. Phase 2 (Scoring) injects realistic costs. Phase 3 (Generator) emits spread-aware EAs. Phase 0 (Onboarding) explains why fixed-spread backtests are forbidden in Tournament mode.

Sources: [The Hidden Reason Your MT4 Backtest Betrays You](https://medium.com/@adrianvolkov167/the-hidden-reason-your-mt4-backtest-betrays-you-unpacking-forex-ea-execution-flaws-d48cd5063cb8), [Best Broker Conditions for MT4/MT5 EAs](https://www.mql5.com/en/blogs/post/767442), [MT4 Strategy Tester errors](https://forextester.com/blog/mt4-strategy-tester/)

---

### Pitfall 6: MT4 .htm parser fragility across broker locales, builds, and report types

**What goes wrong:**
MT4's HTML reports are hand-written by the C++ Strategy Tester code, not generated by a real HTML library. They have:
- Inconsistent whitespace, missing closing tags, malformed nested tables
- Encoding that varies between Windows-1252 (older builds, EU brokers) and UTF-8 (newer builds)
- Locale-dependent decimal separators (`1,234.56` US vs `1.234,56` EU vs `1 234,56` FR)
- Locale-dependent date formats (`2026.04.19 14:30` MT4-default vs `19/04/2026 14:30` some brokers vs `2026-04-19T14:30:00` others)
- Different column orderings depending on broker template overrides
- Embedded GIF equity curve as base64 inside a `<td>` — must be either extracted or skipped without breaking the parser
- Trade-list pagination on long backtests (>10k trades) — older builds split across multiple files
- "Optimization" reports vs "Tester" reports have completely different structures
- MT4 build differences (build 600, 700, 1090, 1382, etc.) emit slightly different HTML

A naive parser written against one broker's fixture will silently produce wrong numbers for other brokers — wrong decimal places, wrong dates, missing trades — and Phalanx will rank strategies based on garbage.

**Why it happens:**
MT4 was written before standardised reporting existed. Each broker gets to customise their installation. There's no schema, no XML, no JSON export — just hand-rolled HTML with `<table>` soup. Developers test against their own broker's fixture, ship, and discover during real-user onboarding that 4 out of 5 brokers produce malformed output.

**How to avoid:**
1. **Fixture-driven parser from day one.** Collect real .htm reports from at least 5 brokers (Pepperstone, IC Markets, FXCM, Alpari, OANDA, plus one EU broker for decimal commas) BEFORE writing the parser. PROJECT.md already calls for 5 broker fixtures — enforce as Phase 1 exit criterion.
2. **Locale detection:** parse the broker name from the report header, look up locale profile (decimal separator, date format) from a `broker_profiles.yaml`. Default to a fallback heuristic (count `.` vs `,` in the largest numeric field).
3. **Encoding detection:** read first 512 bytes, look for BOM, fall back to chardet. Always re-encode to UTF-8 internally.
4. **Resilient HTML parsing:** use `lol_html` or `scraper` (Rust ecosystem) with permissive mode, NOT a strict XML parser. Treat tables as positional grids.
5. **Schema validation after parse:** the parsed result must have N trades where N matches the "Total trades" header field. If mismatch, REJECT the import and surface "parser failed for broker X" — don't silently truncate.
6. **Report-type detection:** check header for "Optimization Report" vs "Strategy Tester Report" — different parsers, route appropriately.
7. **Build-version capture:** parse and store MT4 build number. If a new build appears, run the parser-fixture suite against it before trusting results.
8. **Snapshot tests:** every fixture goes into the test suite. Adding a new broker = adding its .htm to the fixture folder + asserting the parsed output matches a hand-verified golden.

**Warning signs:**
- Parser succeeds but trade count mismatches header total
- All P&L values are off by factor of 100 or 1000 (decimal separator confusion)
- Dates parse to year 2 (locale day/month confusion)
- One broker reports "great results" and another (same EA, same period) reports "loss" — locale parsing bug
- Equity curve has a giant spike at trade #1 (parser misread the GIF base64 as a number)

**Phase to address:**
Phase 1 (MT4 ingestion) — this IS Phase 1. Fixture collection should happen in Phase 0 or Phase 1 prep work. The 5-broker fixture rule is already a PROJECT.md constraint; treat it as a non-negotiable gate.

Sources: [LiteFinance: MT4 Strategy Tester](https://www.litefinance.org/blog/for-professionals/metatrader-4-strategy-tester/), [Different results from different brokers MT4](https://www.mql5.com/en/forum/159215), [MT4 Tester Report docs](https://www.metatrader4.com/en/trading-platform/help/overview/strategy_tester/strategy_tester_report), [QuantAnalyzer formats](https://strategyquant.com/doc/quantanalyzer/formats-supported-in-quantanalyzer/)

---

### Pitfall 7: "Inspired-by" personas drifting toward fabricated quotes and performance claims

**What goes wrong:**
Phalanx Hall of Fame includes Diera Almira, ICT, Rayner Teo, Al Brooks, Tom Hougaard, Ross Cameron — real public traders. The intent is "inspired-by methodology only, with citation links, no fabricated quotes." But under iteration pressure (filling the UI, generating description text, making personas feel alive), the system can drift:
- AI-generated descriptive copy invents quotes that sound like the trader said them
- Synthetic equity curves get displayed without "synthetic" labelling and look like performance claims
- "Methodology" descriptions blend public material with extrapolated "what they probably do" — defamation/misrepresentation risk
- Citation links rot; persona stays, attribution disappears
- Procedural variants ("Diera Almira II", "Almira Aggressive") read as endorsements

If a real trader notices their name attached to fake quotes or a synthetic curve that looks like a track record, it's a cease-and-desist at minimum and a reputation-hit/lawsuit at worst.

**Why it happens:**
Generative systems naturally produce plausible content. Without strict guardrails, "inspired-by" slips into "ventriloquism." Synthetic curves were a prototype shortcut; carrying that habit into v1 is dangerous when real names are attached.

**How to avoid:**
1. **No generated quotes ever.** Persona description fields can hold ONLY (a) hand-written summary text, (b) verbatim quotes with explicit URL citation. If a quote is shown, the URL is shown next to it. No exceptions.
2. **"Inspired-by" badge mandatory** on every Hall of Fame card — visible, not in fine print. Tooltip explains what it means.
3. **No synthetic curves on real-name personas in v1.** Either the curve is from a real backtest of an EA implementing the public methodology (with full disclosure of which methodology, parameters, broker, period) — or there is no curve, just methodology description and citation.
4. **Citation link health checker:** scheduled job (or startup check) that pings every persona's citation URL. Broken links flag the persona for review and either re-attribute or remove from Hall of Fame.
5. **No procedural variants of real names.** "Diera Almira" exists once; "Almira II" does not. Procedural traders use procedurally-generated names from the persona pool, not real-trader-name derivatives.
6. **Compliance review of Hall of Fame copy** before any v1 release. Treat each persona card as published content requiring sign-off.
7. **Takedown protocol documented:** if a real trader requests removal, what's the process? Who acts? How fast? Document before launch.

**Warning signs:**
- Description copy contains a quoted sentence with no URL next to it
- Persona has a curve labeled with a date range and metrics but no source
- Two persona variants share a real trader's surname
- Citation URL returns 404
- Persona description contains specific claims ("Diera made $X in 2023") not in the cited source

**Phase to address:**
Phase 4 (UI port + Hall of Fame) — guardrails and badge design. Phase 0 (PROJECT setup) — takedown protocol drafted. **Compliance review is a release gate.**

Sources: PROJECT.md constraints; [FINRA Regulatory Notice 08-66](https://www.finra.org/rules-guidance/notices/08-66) (fair-and-balanced communications); general defamation/right-of-publicity principles.

---

### Pitfall 8: Demo-only enforcement bypassed by user flag manipulation

**What goes wrong:**
v1 spec says "demo-only forward testing, code-level check that prevents the forward-test module from connecting to any account flagged as live." If the "is_demo" flag is just a boolean in SQLite that the user sets, any technically-inclined user can flip it (or accidentally mis-configure it on a live account that they imported settings from) and Phalanx will start generating EAs and forwarding signals to a real-money account. Compliance posture collapses; if the user loses money, liability arc points back to Phalanx.

**Why it happens:**
"Demo-only" is easy to claim and easy to bypass when enforcement lives in user-editable settings. The MT4 account number itself doesn't reliably tell you demo vs live — brokers use overlapping ranges and some demos look like live accounts to the FIX/MT4 protocol.

**How to avoid:**
1. **Multi-source demo verification at runtime:**
   - Parse the MT4 account configuration file (`config/accounts.ini`) for the `Server=` field; demo servers typically include "demo" or "Demo" in name
   - Query the MT4 terminal via file-based bridge for `AccountInfoString(ACCOUNT_SERVER)` and `AccountInfoInteger(ACCOUNT_TRADE_MODE)` — `ACCOUNT_TRADE_MODE_DEMO` is the only acceptable value
   - Cross-check with broker-name lookup: known demo server name patterns per broker
2. **Refuse to attach to ANY account where demo cannot be positively confirmed.** Default deny.
3. **Display the verified demo state prominently** in the forward-test panel — server name, account number, trade mode — every session, not just at setup.
4. **Re-verify on every session start** and every poll cycle. If trade mode changes (account converted to live), immediately suspend forward-test and notify user.
5. **Log every demo verification check** to an audit trail (`compliance_log` table). For dispute resolution.
6. **First-run gate** as already specified — "not financial advice" + "demo only" — with explicit user acknowledgement stored with timestamp + checksum.
7. **Code-level constant** `LIVE_TRADING_ENABLED = false` that controls the forward-test module's network/file-write paths. To enable live, the constant must change, the build must be re-signed, and the change must pass a separate review. v1 ships with this hardcoded false.

**Warning signs:**
- The system attaches to an account with a server name not matching demo patterns and proceeds without warning
- `compliance_log` shows zero entries (the verification isn't running)
- Forward-test module has any code path that writes to the MT4 trade endpoint without first checking demo state
- User can edit the `is_demo` flag in any UI

**Phase to address:**
Phase 5 (Forward-test on demo) — this is the entire phase's premise. The demo-verification module is the first thing built. Phase 0 — first-run disclaimer gate. **No live broker connection in v1 means the code path literally does not exist, not that it's disabled by config.**

Sources: PROJECT.md constraints (Demo-only enforcement, Compliance + Legal owns gate); [NFA Forex Regulatory Guide](https://www.nfa.futures.org/members/member-resources/files/forex-regulatory-guide.html); [FOREX.com risk disclosure](https://www.forex.com/en-us/terms-and-policies/risk-disclosure/)

---

## Moderate Pitfalls

Real risks that won't kill the project but will cause significant rework, embarrassment, or trust loss.

### Pitfall 9: Position sizing math off by orders of magnitude

**What goes wrong:** MQL4 `OrderSend` lot size is in lots (1.0 = 100k base currency). Generator emits `lots = risk_pct * account_balance / stop_distance_pips / pip_value` and gets the formula wrong by 10×, 100×, or 0.01× depending on which factor was misread. Strategy is built to risk 1% per trade and instead risks 100% per trade (or 0.01%, which looks like the EA isn't trading).

**Prevention:** Generator template includes a `validate_lot_size()` function called before every `OrderSend`. Asserts `lots >= broker.min_lot AND lots <= account_balance * max_risk_pct / pip_value`. Fails loudly. Unit tests for the lot calculation across 10+ symbols (XAUUSD, EURUSD, USDJPY, GBPJPY, etc. — different pip values).

### Pitfall 10: Magic number collisions across procedurally generated EAs

**What goes wrong:** Two generated EAs use the same magic number; when both run on the same account/symbol, one EA closes the other's positions. Backtest runs in isolation, so the bug only manifests when the user runs multiple Phalanx EAs concurrently.

**Prevention:** Generator allocates magic numbers from a SQLite-backed sequence (`magic_number_seq` table); never from random or hash. Reserve high-bit ranges (e.g., 8000000-8999999) as the Phalanx namespace. Persist the assigned magic in `strategies` table. Document the namespace so users running other EAs don't collide. Include `MagicNumber` as an EA input parameter so users can override if needed.

### Pitfall 11: Time-zone bugs (broker GMT offset varies by broker and DST)

**What goes wrong:** MT4 broker servers report time in their own timezone (often EET/EEST for European brokers, GMT for some, UTC for others). DST transitions further shift this. EA logic that says "trade only during London session" calculates session start in broker time, not London time, and either misses the session or trades wildly off-window. Backtest data timestamps reflect broker time too — comparing strategies across brokers without normalising means apples-to-oranges scoring.

**Prevention:** Methodology YAML declares expected session in UTC. Generator emits a `broker_gmt_offset` input parameter. EA computes session windows by converting broker time → UTC → user-intent time. Parser extracts broker timezone from report header (or broker_profiles.yaml lookup). Normalise all stored timestamps to UTC at ingestion time. Display in user's local TZ, store in UTC, compare in UTC.

### Pitfall 12: News filter / weekend handling missing

**What goes wrong:** EA holds positions over weekend gap, market reopens 50 pips away from Friday close, stop loss skipped, account drained. Or: EA enters trade 30 seconds before NFP release, gets a 200-pip slippage spike. Backtest includes these events in historical data, so they "got lucky" sometimes — forward-test gets unlucky.

**Prevention:** Generator emits a `close_before_weekend` input (boolean) and `news_filter_minutes_before/after` inputs. Even basic implementation: refuse to open new positions Friday after 20:00 broker time, force-close all positions Friday at 21:00. News filter v1 = static blackout windows (NFP first Friday of month 12:30-14:30 UTC, FOMC announcement days, etc.) loaded from `economic_calendar.yaml`. v2 can integrate live calendar API.

### Pitfall 13: Tauri IPC payload size for large equity curves

**What goes wrong:** A 10-year backtest with 50,000 trades produces an equity curve of ~50k points. Serialising as JSON and shipping over Tauri IPC to React for chart rendering causes 2-5 second freeze and high RAM. User experience: every leaderboard click feels broken. Tauri 2.0's old JSON-only IPC was a known bottleneck.

**Prevention:** Use Tauri 2.0+ Raw Payloads (binary) for any payload > 100KB. Pre-aggregate equity curves at ingestion: store full curve in SQLite, derive 500-point downsampled version for chart rendering, store both. Send downsampled by default; lazy-load full curve only on user "zoom in." Decimate using LTTB (Largest Triangle Three Buckets) algorithm to preserve visual shape. Stream trade lists with pagination — never ship 50k trade rows in one IPC call.

### Pitfall 14: SQLite WAL mode + Windows file locking + OneDrive sync

**What goes wrong:** SQLite with WAL mode creates `.db-wal` and `.db-shm` sidecar files. Windows file locking + OneDrive/Dropbox/Google Drive sync agents try to upload these mid-write, locking them, causing SQLite errors and potential corruption. User stores Phalanx data in `Documents\Phalanx\` (OneDrive default) and intermittently sees "database is locked" errors or, worse, silent corruption on checkpoint.

**Prevention:** Default storage location is `%LOCALAPPDATA%\Phalanx\` — outside OneDrive sync scope. First-run setup explicitly warns if user attempts to choose a synced folder. Detect OneDrive sync state at startup (`%OneDrive%` env var, sync status API) and refuse if data dir is inside it. Document the default in onboarding. Use WAL but configure `wal_autocheckpoint` to a low value to keep WAL file small. Backup strategy uses the SQLite Backup API, not file copy.

### Pitfall 15: SQLite schema migration breaking existing user data on update

**What goes wrong:** Phalanx v1.1 ships, adds a column, doesn't run migration cleanly, user's tournament history and Hall of Fame get wiped or unreadable. User loses months of work, doesn't trust auto-update again.

**Prevention:** Schema versioning from v1.0 (`schema_version` table). Migration scripts in `migrations/` folder, applied in version order at startup, transactional. Pre-migration backup of the entire DB to `backups/` with timestamp. Rollback capability if migration fails. Migration tests in CI against fixtures from every prior shipped version.

### Pitfall 16: Methodology YAML schema drift after generator built

**What goes wrong:** Methodology YAML schema gets "small additions" after the generator is built — a new field here, a renamed key there. Old methodology files become incompatible. Either the user can't load old files (data loss) or the generator silently picks defaults (wrong EA behavior). Generator becomes a tangle of "if field exists else default" branches.

**Prevention:** Methodology YAML has explicit `schema_version` field. Loader migrates old versions forward via deterministic transform functions (one per version bump). Schema is FROZEN before generator phase begins (already a PROJECT.md constraint — enforce it as a Phase 2 exit criterion). Schema lives in `methodologies/_schema.json` (JSON Schema) so it can be validated programmatically. Adding fields = bump minor version + write migration. Removing fields = bump major version + write migration + warn user.

### Pitfall 17: Generated MQL4 fails to compile (cryptic MetaEditor errors)

**What goes wrong:** Generator emits `.mq4` syntax that MetaEditor refuses to compile. User opens MT4, sees a red X, no idea what to do. Generator can't detect compile errors because compilation is external (MetaEditor process).

**Prevention:** Ship a compilation step inside the generator: invoke `metaeditor.exe /compile:"path.mq4"` after writing, parse the resulting `.log` file, surface errors in Phalanx UI. Detect MetaEditor location during onboarding (`MT4/metaeditor.exe`). Fail loudly if compile fails; do NOT save the broken EA to `Experts/`. Maintain a known-good baseline EA template that always compiles; new methodologies build on top via well-tested transforms. Snapshot tests: every methodology template compiles in CI against a checked-in MetaEditor (or skip locally if not present).

### Pitfall 18: Long-running operations without progress feedback

**What goes wrong:** Parsing a 50k-trade backtest takes 30 seconds. Batch-generating 200 EAs takes 2 minutes. Scoring a tournament round takes 5 minutes. Without progress UI, user thinks the app froze and force-quits, corrupting state.

**Prevention:** Every Rust-side long operation emits Tauri events (`emit('parser:progress', { current, total, stage })`). Frontend has a global "operations in progress" panel (like a Chrome download bar). All long ops are cancellable (cancellation token in Rust, send `cancel:operation` event from frontend). Operations that mutate state are transactional — cancel = rollback. Time budget per operation logged so future versions can optimise.

---

## Minor Pitfalls

Real risks but lower-impact or well-trodden ground.

### Pitfall 19: Frontend bundle bloat from chart libraries

**What goes wrong:** Bundling Plotly (~3MB) or Chart.js + plugins + zoom + financial-chart packs adds 5-10MB to the Tauri app, defeating the "10MB bundle" thesis.

**Prevention:** Use `lightweight-charts` by TradingView (~50KB) or `uPlot` (~40KB). Both designed for financial time series, both significantly lighter than Plotly/Chart.js. Lazy-load only chart types in use.

### Pitfall 20: State management drift between Rust core and React UI

**What goes wrong:** React store and Rust SQLite get out of sync — UI shows old leaderboard while DB has been updated by background scoring. User clicks "view top-3," sees stale data, takes action based on it.

**Prevention:** Single source of truth = SQLite. React queries via Tauri IPC, never holds long-lived derived state. Rust emits change events (`emit('leaderboard:updated')`) when DB mutations happen; React subscribes and refetches. Tanstack Query (or equivalent) with invalidation on event = standard pattern.

### Pitfall 21: First-run friction (find MT4 folder, run first backtest)

**What goes wrong:** New user opens Phalanx, faces "where is your MT4 folder?" dialog with no help. Doesn't know it's in `%APPDATA%/MetaQuotes/Terminal/{HASH}`. Quits.

**Prevention:** Onboarding wizard auto-discovers MT4 installations: scan `%APPDATA%/MetaQuotes/Terminal/`, list found terminals with broker names, let user pick. Provide a "browse" fallback. Include screenshots in the docs. After folder selected, demonstrate ingestion with a bundled sample .htm fixture so the user sees the pipeline work before they have to produce their own report.

### Pitfall 22: Equity-curve charts unreadable on small screens

**What goes wrong:** Tournament UI assumes wide desktop; on a 13" laptop, leaderboard + chart + trade list all squashed; user can't read anything.

**Prevention:** Min-width design assumption documented (target 1366×768 minimum). Responsive collapse: charts go full-width on narrow screens, leaderboard becomes scrollable list, trade detail moves to modal. Don't try to be mobile-friendly — Phalanx is desktop-only.

### Pitfall 23: Methodology registry editor too technical for non-engineers

**What goes wrong:** YAML editing in-app requires knowing YAML, knowing the schema, knowing valid field values. Even a power-trader user finds it intimidating.

**Prevention:** Two-tier UI: Form mode (dropdowns, sliders, validated inputs against the schema) + Raw YAML mode (Monaco editor with schema-driven autocomplete + inline validation). Default to Form mode. Power users can switch. Schema docs visible alongside the editor. "Validate" button before save.

### Pitfall 24: Auto-update breakage with code-signing certs

**What goes wrong:** Tauri auto-updater requires signing key for update verification (separate from OS code-signing). Key gets lost, updater stops working, user stuck on stale version. Or: OS code-signing cert expires; new builds trigger SmartScreen warnings; user thinks Phalanx is malware.

**Prevention:** Both signing keys stored in 1Password / Bitwarden vault with documented rotation procedure. Cert expiry calendar reminder 60 days before. Use Azure Key Vault for OS code-signing (post-2023 industry standard for HSM). Document the renewal procedure in `OPERATIONS.md`. Updater key has a backup keypair embedded so a single key loss isn't terminal.

### Pitfall 25: Tournament symbol selection bias (survivorship)

**What goes wrong:** User picks "best" symbols based on past performance, tests strategies on those, ranks results. Tournament becomes "which strategies happened to fit the symbols that happened to do well in this period" — pure survivorship bias.

**Prevention:** Tournament mode declares the symbol set per season (locked: e.g., EURUSD + GBPUSD + USDJPY + XAUUSD + WTI). Same symbols for every entrant in that season. Lab mode allows arbitrary symbol selection but doesn't feed scoring. Document the symbol-selection rationale per season as part of season metadata (the "rules of this season").

---

## Technical Debt Patterns

Shortcuts that look reasonable but compound into pain. Read the "When Acceptable" column carefully — some are NEVER acceptable for Phalanx.

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| Hardcoded strategy strings inside Rust (replicating prototype's mistake) | Fast to ship Phase 3 EA generator | Every methodology change = code change + rebuild + reship; the whole "registry" point dies | **Never** — the registry IS the architecture |
| Skip walk-forward validation for v1 ("we'll add it") | Phase 2 ships in half the time | Every score in season 1 is overfitting noise; user trust collapses; retrofit means re-scoring history | **Never** — walk-forward is the value prop |
| Parser tested against only 1 broker fixture | Phase 1 ships in days | Silent data corruption for 80% of users; "Phalanx says my EA is great" with garbage numbers underneath | **Never** — 5-broker rule is in PROJECT.md |
| Fixed spread / zero commission in tournament mode | Easier scoring math | Strategies optimised for fantasy conditions die in forward-test | **Never** in Tournament; OK in Lab with banner warning |
| Use synthetic curves on Hall of Fame personas | UI looks complete in v1.0 | Continues prototype's exact failure; legal/reputational risk | **Never** with real names; OK on procedural personas with explicit "synthetic" label |
| Skip schema versioning on methodology YAML | Faster Phase 2 | Cannot evolve schema without breaking user files | **Never** — version from file 0001 |
| Demo-only flag as user-editable boolean | Faster Phase 5 | Trivially bypassed; compliance posture is theatre | **Never** — multi-source verification mandatory |
| Plotly/Chart.js for charts | Familiar, batteries-included | Bundle blows past 10MB Tauri thesis | OK if bundle stays < 15MB and lightweight-charts proves insufficient |
| WAL mode SQLite without OneDrive guard | Better write performance | Random "database locked" errors for users in Documents folder | OK with default-location-outside-OneDrive enforcement |
| Single hardcoded magic number per methodology family | Simpler generator | Multi-EA collisions; user runs 5 EAs, 4 fight for the same orders | **Never** — sequence-based assignment from day one |
| Skip OOS-degradation penalty in Tournament scoring | Simpler score formula | Tournament becomes overfitting contest | **Never** in Tournament; Lab can show raw IS score |
| `Close[0]` in MQL4 generator templates | Simpler code paths | Look-ahead bias contaminates every generated EA | **Never** — lint pass blocks at generation |
| Skip MetaEditor compile step in generator | Faster batch generation | Users get broken EAs with no error context | **Never** — compile-or-fail-loudly mandatory |

---

## Integration Gotchas

Common mistakes when connecting to MT4 and external data.

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| MT4 `Experts/` folder write | Drop file, assume MT4 picks it up | Write to temp, atomic-rename, then trigger MT4 EA-list refresh via UI hint to user (MT4 doesn't auto-watch) |
| MT4 backtest report ingestion | Watch folder for new .htm files | v1 is **manual import only** (per PROJECT.md); watcher is v2; manual import lets user verify before commit |
| MT4 account info for demo verification | Read SQLite settings only | Multi-source: parse `accounts.ini`, query `AccountInfoInteger(ACCOUNT_TRADE_MODE)` via file bridge, cross-check broker server name |
| Tickstory / Dukascopy data | Trust user's data is good | Verify modelling quality field in ingested reports; reject Tournament submissions below 99% |
| MetaEditor compilation | Assume `metaeditor.exe` is in PATH | Discover during onboarding; store path in settings; fall back to user-prompt if missing; show clear "MT4 not detected" error |
| Broker timezone | Assume UTC or assume user's local TZ | Per-broker timezone profile in `broker_profiles.yaml`; parse from report header where present; normalise all stored timestamps to UTC |
| Symbol naming across brokers | Assume "EURUSD" is universal | Brokers use suffixes ("EURUSD.r", "EURUSDm", "EURUSD#"); methodology YAML declares base symbol; ingestion normalises via broker profile |
| Decimal point parsing | Use `parse::<f64>()` directly | Locale-aware: detect via broker profile + heuristic (count `.` vs `,` in largest field); normalise before parse |
| Date parsing | Assume one format | Try ISO 8601 → MT4-default (`yyyy.mm.dd HH:MM`) → European (`dd/mm/yyyy`) → fail with clear error including which broker |
| GIF chart in .htm | Try to parse the base64 | Skip the `<img>` tag entirely; equity curve is reconstructed from trade list, not the GIF |

---

## Performance Traps

Patterns that work in early dev but break at real-data scale.

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| Loading entire trade history into memory for chart | UI freeze when viewing 10-year backtest | Server-side downsampling (LTTB to ~500 points); lazy-load full data on zoom | At ~5k trades on slower machines, ~50k on fast ones |
| JSON IPC for binary data (equity curves, trade lists) | Multi-second IPC latency, RAM spikes | Tauri 2.0 Raw Payloads / binary IPC for payloads > 100KB | At ~1MB payload size |
| Synchronous parsing of large .htm in main thread | UI unresponsive during ingestion | Parse in dedicated Tokio task; emit progress events | At ~10k trade reports |
| Re-scoring entire tournament on every update | Score recalc takes minutes | Incremental scoring: only recompute affected strategies; cache score components | At ~500 strategies per season |
| Walk-forward optimization in single thread | Hours per strategy | Parallel evaluation of OOS windows (Rayon); each window independent | At ~100 parameter combinations |
| Storing equity curve as JSON blob in SQLite | Slow queries, can't index | Separate `equity_points` table with `(strategy_id, timestamp, equity)` rows + index | At ~1k strategies × 5k points each |
| MetaEditor compile per EA (sequential) | Batch generation takes hours | Parallel compile (multiple metaeditor processes); batch by methodology family | At ~50 EAs per batch |
| Loading all methodology YAMLs at every operation | Slow startup, slow generator | Load once at startup, cache in-memory, invalidate on file watcher event | At ~100 methodologies |

---

## Security Mistakes

Domain-specific issues for a desktop app that touches the user's broker integration.

| Mistake | Risk | Prevention |
|---------|------|------------|
| Storing demo broker credentials in plaintext SQLite | Credential theft if attacker reads DB file | Use OS keychain via `keyring-rs`; SQLite stores reference only |
| Logging trade details with account number | PII / financial data leak in support bundles | Redact account numbers before any log file write; account-number column hashed in `compliance_log` |
| Allowing arbitrary path in "MT4 folder" setting | Path traversal — user could write EA files anywhere | Whitelist: must end in `MetaQuotes/Terminal/{HASH}` pattern; validate before any write |
| Auto-update HTTPS without signature verification | MITM attacker injects malicious update | Tauri updater REQUIRES signature key; never disable; bundle public key in app |
| Methodology YAML accepts arbitrary code (e.g. eval-style fields) | Malicious methodology YAML executes code | Schema is data-only; no code paths in YAML; code generation uses templates with parameter substitution, not eval |
| Sharing exported strategies including absolute paths | Reveals user's home dir / username in share | Strip absolute paths from export bundles; use relative or token paths |
| Live broker connection code exists but is "disabled" | Single boolean flip activates real-money trading | Code path literally absent from v1 build; live trading is a separate future build with its own compliance pass |
| Trusting MT4 report claims about account being demo | Report can be edited / forged | Live re-verification at session start, not import-time |
| Crash dumps include trade data | Sensitive data in error reports sent to dev | Crash handler scrubs known sensitive fields before submission; opt-in only |
| WebView has access to file system via Tauri allowlist | Frontend XSS → file write/read | Strict CSP; minimal allowlist; no `shell:open` of user-supplied paths |

---

## UX Pitfalls

Domain-specific user-experience traps.

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| Showing IS Sharpe in headline number, OOS in fine print | User makes decisions on the wrong number; learned helplessness when forward-tests disappoint | OOS metrics are headline; IS shown as secondary; degradation indicator next to score |
| "Top-3" without confidence indicator | User assumes top-3 are guaranteed winners; first failure breaks trust | Show forward-test track record on top-3; "candidate" vs "validated" status; degradation history visible |
| Methodology YAML editor with no examples | User can't get started; abandons feature | Bundle 5-10 documented exemplar methodologies with comments; "duplicate this and edit" workflow |
| Forward-test results lag backtest with no explanation | User blames the tool, not the strategy | Inline explainer: "Backtest assumes X spread; live broker spread is Y; expected drag = Z pips/trade" — shown next to divergence |
| Long operation freezes UI with no progress | User thinks app crashed | Progress + cancellation everywhere — see Pitfall 18 |
| Requiring Tickstory setup with no in-app guidance | Onboarding cliff; user can't reach Tournament mode | Embedded video / step-by-step wizard; "import this fixture file to test the pipeline before you set up tick data" |
| "Synthetic curve" labels too subtle | User reads it as performance | Bold "SYNTHETIC — not real backtest" badge with tooltip; different background color |
| Leaderboard sortable by any metric, with no anti-gaming | User sorts by total return; martingale strategies top the list; user trades them | Default sort = composite score (with all guards); allow other sorts but show warning ("This view ignores risk metrics") |
| Hall of Fame personas with weak attribution UI | User assumes endorsement | "Inspired-by" badge prominent + clickable to source citation; no implication of affiliation |
| Demo-only badge shown only at setup | User forgets after months of use; assumes app would warn if it switched | Persistent badge in titlebar; re-acknowledge yearly |

---

## "Looks Done But Isn't" Checklist

Things that appear complete in demo but are missing critical pieces. Reviewer checklist before marking phases as done.

- [ ] **Parser:** Often missing fixtures from EU brokers (decimal commas) — verify against ≥ 5 broker fixtures including ≥ 1 EU
- [ ] **Parser:** Often missing modelling-quality field extraction — verify field is in DB and visible in UI
- [ ] **Parser:** Often missing trade-count validation — verify parser rejects partial parses (count mismatch)
- [ ] **Generator:** Often missing look-ahead bias lint — verify lint catches `Close[0]`/`iClose(.., 0)` in signal logic before write
- [ ] **Generator:** Often missing compile step — verify `metaeditor.exe /compile` is invoked and errors surface in UI
- [ ] **Generator:** Often missing magic-number collision prevention — verify sequence allocation, not random
- [ ] **Generator:** Often missing position-size validation — verify generated EAs have lot-size sanity checks at runtime
- [ ] **Generator:** Often missing weekend / news handling — verify `close_before_weekend` and `news_blackout` are emitted
- [ ] **Scoring:** Often missing OOS-degradation penalty — verify tournament submissions without OOS metadata are rejected
- [ ] **Scoring:** Often missing structural risk filter — verify martingale/grid detector runs before scoring
- [ ] **Scoring:** Often missing tail-risk metrics in composite — verify `max_consecutive_losses` and `worst_month` are in formula
- [ ] **Scoring:** Often missing minimum-trades gate — verify strategies with < 200 trades are excluded from ranking
- [ ] **Tournament:** Often missing symbol-set lock — verify season has fixed symbol set and entrants must use it
- [ ] **Tournament:** Often missing parameter sensitivity check — verify ±10% / ±20% perturbation results are stored
- [ ] **Tournament:** Often missing season-over-season tracking — verify previous-season top-3 performance shows in current-season UI
- [ ] **Forward-test:** Often missing multi-source demo verification — verify connect to live-flagged account is refused
- [ ] **Forward-test:** Often missing periodic re-verification — verify trade-mode is rechecked every poll, not just at attach
- [ ] **Forward-test:** Often missing audit log — verify `compliance_log` writes for every demo check
- [ ] **Forward-test:** Often missing divergence canary — verify > 30% backtest-vs-forward divergence triggers alert
- [ ] **Hall of Fame:** Often missing citation links on quotes — verify EVERY quote has a clickable URL next to it
- [ ] **Hall of Fame:** Often missing "synthetic" labels on curves — verify badge is prominent, not in fine print
- [ ] **Hall of Fame:** Often missing takedown protocol — verify documented process exists for trader removal requests
- [ ] **Hall of Fame:** Often missing citation-link health check — verify scheduled job checks all URLs and flags 404s
- [ ] **Compliance:** Often missing first-run gate — verify "not financial advice" + "demo only" requires explicit acknowledgement stored
- [ ] **Compliance:** Often missing prominent disclaimer in trade-related screens — verify present, not just splash
- [ ] **Storage:** Often missing OneDrive-detection guard — verify default location is `%LOCALAPPDATA%` and synced-folder choice triggers warning
- [ ] **Storage:** Often missing schema migration tests — verify CI runs migrations against fixtures from every prior version
- [ ] **Storage:** Often missing pre-migration backup — verify backup file is written before any migration runs
- [ ] **UI:** Often missing progress + cancellation on long ops — verify every > 2-second operation has both
- [ ] **UI:** Often missing "operations in progress" panel — verify global status indicator exists
- [ ] **Methodology:** Often missing schema version field — verify YAML files include `schema_version`
- [ ] **Methodology:** Often missing migration scripts — verify forward-migrations exist for every schema bump
- [ ] **Bundle:** Often missing chart-library-size discipline — verify total bundle stays under 15MB

---

## Recovery Strategies

When a pitfall occurs despite prevention, what to do.

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| Parser corrupts data for one broker (Pitfall 6) | MEDIUM | 1. Add broker's fixture to test suite; 2. Fix parser; 3. Mark all affected `backtest_runs` as `parser_version_X_invalid`; 4. Prompt user to re-import affected reports; 5. Re-score affected strategies |
| Look-ahead bias discovered in shipped methodology (Pitfall 2) | HIGH | 1. Fix template; 2. Mark all strategies generated from that methodology as `look_ahead_suspect`; 3. Exclude from leaderboards; 4. Re-generate + re-backtest; 5. Communicate to user with explanation |
| Overfitting suspected in shipped season (Pitfall 3) | HIGH | 1. Run forward-test divergence analysis on top-N from that season; 2. If degradation > threshold, retroactively annotate season as "v1.0 scoring (overfitting risk known)"; 3. Future seasons use new gates; 4. Don't retroactively change scores (user trust) |
| Martingale strategy ranked top-1 (Pitfall 4) | MEDIUM | 1. Manual review of generated MQL4 confirms; 2. Add detection rule covering this pattern; 3. Demote in current season with audit note; 4. Add to test fixtures so regression test catches future cases |
| Demo-only check bypassed (Pitfall 8) | CRITICAL | 1. Disable forward-test module immediately via auto-update; 2. Audit `compliance_log` for any live-account interactions; 3. If any live activity occurred — direct user contact; 4. Patched build with strengthened checks; 5. Compliance/Legal review |
| Hall of Fame trader complaint (Pitfall 7) | MEDIUM-HIGH | 1. Take down within 24h (already-documented protocol); 2. Acknowledge in writing; 3. Remove from Hall of Fame; 4. Migrate any user-saved data referencing the persona to a generic methodology label; 5. Public note in changelog |
| OneDrive corrupts SQLite (Pitfall 14) | HIGH | 1. Detect on startup via integrity check (`PRAGMA integrity_check`); 2. Restore from backup (if backup-on-launch is enabled); 3. If no backup, attempt SQLite recovery tools (`.recover`); 4. Worst case: user re-imports backtests from .htm files (one reason to keep .htm as source of truth, not just the parsed data) |
| Magic-number collision discovered live (Pitfall 10) | MEDIUM | 1. Audit which strategies share the magic; 2. Reassign one of them; 3. Halt forward-test for affected EAs; 4. Manual reconciliation of which trades belonged to which EA |
| Auto-update key lost (Pitfall 24) | HIGH | 1. Use backup signing key (if pre-provisioned); 2. If no backup, ship next version with new key + manual download instructions in changelog; 3. Some users will be stuck on stale version — accept and learn |

---

## Pitfall-to-Phase Mapping

How roadmap phases should address these pitfalls. Phase numbers are speculative until roadmap is built — use as ordering hints.

| Pitfall | Prevention Phase | Verification |
|---------|------------------|--------------|
| 1. Synthetic-tick masquerading as real | Phase 0 (onboarding) + Phase 1 (parser extracts field) + Phase 2 (Tournament gate) | Tournament submission with quality < 99% rejected; visible badge shown in UI |
| 2. MQL4 look-ahead bias | Phase 3 (generator lint) + Phase 5 (forward-test divergence canary) | Lint test catches `Close[0]` in signal logic; divergence > 30% triggers freeze |
| 3. Overfitting via IS-only optimization | Phase 2 (Tournament engine + walk-forward + OOS penalty) | Tournament rejects no-OOS submissions; OOS-degradation in score formula; sensitivity check stored |
| 4. Smoothness gameable by martingale | Phase 2 (structural risk filter + tail-risk in score) + Phase 3 (refuse to generate martingale unless flagged) | Detector test against known martingale template; min-trades gate; tail penalty in formula |
| 5. Spread/slippage/commission ignored | Phase 1 (parser extracts) + Phase 2 (score injects) + Phase 3 (generator emits aware) | Tournament rejects spread=0 reports; score reflects realistic costs |
| 6. Parser fragility across brokers | Phase 1 (fixture-driven from day one, ≥ 5 brokers) | Fixture suite passes for all 5+ broker .htm files; locale + encoding detection covered |
| 7. "Inspired-by" persona drift | Phase 4 (UI guardrails) + Phase 0 (takedown protocol drafted) | Compliance review of every persona card before release; citation health checker scheduled |
| 8. Demo-only enforcement bypassed | Phase 5 (multi-source verification) + Phase 0 (first-run gate, hardcoded constant) | Tests: cannot connect to live-flagged account; re-verification on every poll; audit log writes |
| 9. Position sizing math errors | Phase 3 (generator validates lots; unit tests across symbols) | Unit test lot calc on XAUUSD, EURUSD, USDJPY, GBPJPY |
| 10. Magic number collisions | Phase 3 (sequence allocation, persisted) | Two generated EAs never share a magic; namespace documented |
| 11. Time-zone bugs | Phase 1 (parser normalises to UTC) + Phase 3 (generator emits offset param) | All stored timestamps UTC; methodology session windows correct after broker change |
| 12. News/weekend handling missing | Phase 3 (generator emits filters) | Generated EA respects weekend close + news blackout in test |
| 13. Tauri IPC payload size | Phase 2 (downsampling at scoring) + Phase 4 (binary IPC for charts) | 50k-trade backtest renders in < 1s; payload < 200KB for chart data |
| 14. SQLite WAL + OneDrive | Phase 0 (default location outside OneDrive; sync detection) | Default install to `%LOCALAPPDATA%`; warning if user picks synced folder |
| 15. Schema migration breaks data | Phase 0 (schema version + migrations folder) + every phase that adds tables | Migration tests in CI from every prior version; pre-migration backup |
| 16. Methodology YAML schema drift | Phase 2 (schema frozen before generator) + Phase 3 (versioned migrations) | Schema lives in `_schema.json`; YAML files have `schema_version`; loader migrates |
| 17. Generated MQL4 fails to compile | Phase 3 (compile step in generator; fail loudly) | Every generated EA compiles in CI against checked-in MetaEditor or dev MT4 install |
| 18. Long ops without progress | Every phase emitting Rust-side ops | Operations panel exists; cancellation works; progress events tested |
| 19. Frontend bundle bloat | Phase 4 (UI port; chart lib choice) | Bundle stays < 15MB; lightweight-charts or uPlot used |
| 20. State drift Rust ↔ React | Phase 4 (Tanstack Query + event invalidation pattern established) | UI reflects DB changes within 1 polling interval; no stale leaderboard |
| 21. First-run friction | Phase 0 (onboarding wizard with auto-discover + sample fixture) | New-user can ingest sample backtest within 5 minutes of install |
| 22. Charts unreadable on small screens | Phase 4 (responsive collapse) | Manual test on 1366×768 viewport |
| 23. YAML editor too technical | Phase 2 / Phase 4 (form-mode + YAML-mode + bundled exemplars) | Non-engineer can create new methodology in form mode |
| 24. Auto-update / cert breakage | Phase 0 (operations doc; key vault; backup keypair) | Signing keys in vault; rotation procedure documented; cert expiry tracked |
| 25. Symbol survivorship bias | Phase 2 (locked symbol set per season) | Season metadata includes symbol set; entrants must use it |

---

## Sources

### MT4 / MQL4 / Backtesting Science (HIGH confidence — multiple sources)

- [How to Use MT4 Strategy Tester & Fix Common Backtesting Errors — Forex Tester Online](https://forextester.com/blog/mt4-strategy-tester/)
- [iClose() issue when backtesting Vs. forward testing — MQL5 forum](https://www.mql5.com/en/forum/123141)
- [Backtesting with Open[0] and Close[0] — MQL5 forum](https://www.mql5.com/en/forum/117460)
- [iTime and iBarShift wrong values for multi-timeframe — MQL5 forum](https://www.mql5.com/en/forum/160159)
- [iClose docs — MQL4 Reference](https://docs.mql4.com/series/iclose)
- [Operation of Programs in the Strategy Tester — MQL4 docs](https://docs.mql4.com/runtime/testing)
- [How I get 99.9% modelling quality on MT4 — BabyPips](https://forums.babypips.com/t/how-i-get-99-9-modelling-quality-on-mt4/64592)
- [Tick Data Suite — EAReview](https://eareview.net/tick-data-suite)
- [The Hidden Reason Your MT4 Backtest Betrays You — Adrian Volkov, Medium](https://medium.com/@adrianvolkov167/the-hidden-reason-your-mt4-backtest-betrays-you-unpacking-forex-ea-execution-flaws-d48cd5063cb8)
- [Best Broker Conditions for MT4/MT5 EAs — MQL5 blog 2026](https://www.mql5.com/en/blogs/post/767442)
- [Different results from different brokers — MQL5 forum](https://www.mql5.com/en/forum/159215)
- [What is a Magic Number in MQL4 Code? — Trading Strategies Academy](https://trading-strategies.academy/archives/646)
- [Migrating MT4 EA: Multiple Magic Numbers — MQL5 forum](https://www.mql5.com/en/forum/307871)
- [LiteFinance: MT4 Strategy Tester](https://www.litefinance.org/blog/for-professionals/metatrader-4-strategy-tester/)

### Walk-Forward / Overfitting (HIGH confidence)

- [Walk Forward Optimization — Wikipedia](https://en.wikipedia.org/wiki/Walk_forward_optimization)
- [Walk-Forward Analysis: Production-Ready Comparison — Stanciu, Medium](https://medium.com/@NFS303/walk-forward-analysis-a-production-ready-comparison-of-three-validation-approaches-69cd25fc9fc7)
- [How to Use Walk Forward Analysis: You May Be Doing It Wrong — Unger Academy](https://ungeracademy.com/posts/how-to-use-walk-forward-analysis-you-may-be-doing-it-wrong)
- [Walk Forward Optimization — QuantConnect docs](https://www.quantconnect.com/docs/v2/writing-algorithms/optimization/walk-forward-optimization)
- [What Is Overfitting in Trading Strategies? — LuxAlgo](https://www.luxalgo.com/blog/what-is-overfitting-in-trading-strategies/)
- [Walk-Forward Optimization Introduction — QuantInsti](https://blog.quantinsti.com/walk-forward-optimization-introduction/)

### Sharpe / Tail Risk / Smoothness Gameability (MEDIUM-HIGH confidence)

- [Sharpe Ratio for Algorithmic Trading — QuantStart](https://www.quantstart.com/articles/Sharpe-Ratio-for-Algorithmic-Trading-Performance-Measurement/)
- [Sharpe Ratio — Wikipedia](https://en.wikipedia.org/wiki/Sharpe_ratio)
- [Understanding Sharpe Ratios When Selecting Trading Algorithms — Breaking Alpha](https://breakingalpha.io/insights/understanding-sharpe-ratios-selecting-trading-algorithms)
- [Navigating Live Trading Risk: Sharpe vs Other Measures — Landolfi, Medium](https://medium.com/@francesco.landolfi/navigating-live-trading-risk-mapping-sharpe-ratio-to-essential-performance-measures-for-strategy-e392b231c4f0)

### Tauri / SQLite / Windows (HIGH confidence — official + community)

- [Tauri 2.0 Stable Release (Raw Payloads / IPC rewrite)](https://v2.tauri.app/blog/tauri-20/)
- [Windows Code Signing — Tauri v2 docs](https://v2.tauri.app/distribute/sign/windows/)
- [Ship Your Tauri v2 App Like a Pro: Code Signing — DEV Community](https://dev.to/tomtomdu73/ship-your-tauri-v2-app-like-a-pro-code-signing-for-macos-and-windows-part-12-3o9n)
- [SQLite plugin WAL and encryption — tauri-apps issue 12416](https://github.com/tauri-apps/tauri/issues/12416)
- [SQLite User Forum: Locking issues on multi-user database](https://sqlite.org/forum/info/a6675453ecd9af62d13d55fb38562a2e93c434c57f7994b34a4fae91506a3214?t=c)
- [SQLite WAL doc — wal-lock.md](https://github.com/sqlite/sqlite/blob/master/doc/wal-lock.md)
- [SQLite locked on Windows after close() in WAL — Bun issue 25964](https://github.com/oven-sh/bun/issues/25964)
- [OneDrive: Fixing Sync Conflict Issues — SFU TeamDynamix KB](https://sfu.teamdynamix.com/TDClient/255/ITServices/KB/ArticleDet?ID=3817)
- [SQLite Database is locked — OneDrive issue](https://github.com/skilion/onedrive/issues/54)
- [Tauri + SQLite — DEV Community](https://dev.to/randomengy/tauri-sqlite-p3o)

### Compliance / Disclaimers (MEDIUM confidence — US-centric, non-US needs separate research)

- [NFA Forex Transactions Regulatory Guide](https://www.nfa.futures.org/members/member-resources/files/forex-regulatory-guide.html)
- [FINRA Regulatory Notice 08-66 — Forex Communications](https://www.finra.org/rules-guidance/notices/08-66)
- [FOREX.com US Risk Disclosure](https://www.forex.com/en-us/terms-and-policies/risk-disclosure/)
- [Forex Broker Regulation Explained — Innreg](https://www.innreg.com/blog/forex-broker-regulation)

### Project Context (HIGH confidence — primary source)

- `F:/AI Project/PROJECTS/Trading Arena - Phalanx/.planning/PROJECT.md` — constraints, key decisions, out-of-scope items

---

*Pitfalls research for: Phalanx (local-first MT4 trading-strategy tournament platform)*
*Researched: 2026-04-19*
*Coverage: MT4 ingestion, MQL4 generation, backtesting science, tournament/scoring design, Tauri/desktop, compliance/legal, UX*
*Confidence summary: HIGH on technical pitfalls (MT4, MQL4, Tauri, SQLite — multiple verified sources); MEDIUM on tournament-design and smoothness-gameability pitfalls (extrapolated from quant-finance literature, not Phalanx-specific); MEDIUM on compliance specifics (US-centric sources; UK/EU/APAC regulatory specifics not covered — flag for jurisdiction-specific research before launch).*
