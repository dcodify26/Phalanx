---
phase: 03-mql4-ea-generator
plan: 02
subsystem: mql4-generator-engine
tags: [rust, mql4, tera, codegen, sha2, snapshot, look-ahead-lint, compliance]

# Dependency graph
requires:
  - phase: 03-mql4-ea-generator
    plan: 01
    provides: phalanx-mql4-lint pure crate (4 rules), shift_literal ParameterKind, Wave 2+3 placeholder files

provides:
  - phalanx-mql4-gen real body (render API, RenderContext, EaMetadata, TraderSpec, GeneratorError)
  - donchian-breakout-baseline real MQL4 body (195-line Tera template, lint-clean)
  - _macros.tera shared risk block (GEN-04 + GEN-06 + GEN-07, Phase 3.1 reuse)
  - 8×N snapshot harness scaffold (1×N populated: donchian × XAUUSD + GBPJPY)
  - metadata header prepend invariant (Compliance audit-load-bearing)
  - lint integration test (build-time agreement: render → 0 lint findings)

affects: [03-04-generate-command, 03-05-generate-ui, 03-06-phase-3-1-backfill]

# Tech tracking
tech-stack:
  added:
    - sha2 = "0.10" (SHA-256 for trader_spec_fingerprint in phalanx-mql4-gen)
    - insta promoted to workspace dep (was per-crate "1.40" in mt4-parser + scoring; now workspace)
  patterns:
    - Header-prepended-in-Rust-not-template: metadata header emitted outside Tera render — template authors cannot drop the synthetic-curve disclaimer (Compliance invariant)
    - Parameterised (slug, symbol) snapshot harness: const FIXTURES slice, Phase 3.1 extends without rewrite
    - Bid/Ask-banned-even-in-comments: raw spread variables must not appear anywhere in rendered template output (or raw .tera source) — use MarketInfo(MODE_ASK/BID) throughout
    - MarketInfo-over-raw-spread: MODE_ASK/MODE_BID instead of Bid/Ask literals, required by phalanx-mql4-lint banned_tokens rule (no comment-awareness)
    - Locked fixture values for snapshot determinism: generator_version, generated_at, magic_number, trader_id all pinned in test — never from env!() or SystemTime

key-files:
  created:
    - phalanx/src-tauri/crates/phalanx-mql4-gen/src/context.rs
    - phalanx/src-tauri/crates/phalanx-mql4-gen/src/error.rs
    - phalanx/src-tauri/crates/phalanx-mql4-gen/src/metadata.rs
    - phalanx/src-tauri/crates/phalanx-mql4-gen/tests/lint_integration.rs
    - phalanx/src-tauri/crates/phalanx-mql4-gen/tests/snapshot.rs
    - phalanx/src-tauri/crates/phalanx-mql4-gen/tests/snapshots/snapshot__donchian_breakout_baseline_XAUUSD.snap
    - phalanx/src-tauri/crates/phalanx-mql4-gen/tests/snapshots/snapshot__donchian_breakout_baseline_GBPJPY.snap
    - phalanx/templates/mql4/_macros.tera
  modified:
    - phalanx/src-tauri/crates/phalanx-mql4-gen/src/lib.rs (placeholder replaced with real render API)
    - phalanx/src-tauri/crates/phalanx-mql4-gen/Cargo.toml (real deps: sha2, insta workspace, regex workspace)
    - phalanx/src-tauri/Cargo.toml (insta promoted to workspace dep)
    - phalanx/src-tauri/crates/phalanx-mt4-parser/Cargo.toml (insta → workspace)
    - phalanx/src-tauri/crates/phalanx-scoring/Cargo.toml (insta → workspace)
    - phalanx/templates/mql4/donchian-breakout-baseline.v1.tera (placeholder → 195-line real body)
    - phalanx/methodologies/donchian-breakout-baseline.v1.yaml (updated params + GBPJPY symbol)
    - phalanx/src-tauri/crates/phalanx-methodology/tests/schema_validation.rs (updated assertions)

key-decisions:
  - "Metadata header PREPENDED in Rust (outside Tera render): template authors cannot drop the synthetic-curve disclaimer — it is injected by emit_header() after render(), invisible to the template. This is the Compliance audit-load-bearing invariant. SYNTHETIC_CURVE_DISCLAIMER const is a pub export so Compliance audits can grep it."
  - "Tera autoescape explicitly disabled via tera.autoescape_on(vec![]): MQL4 code uses { } extensively; without this flag MQL4 braces would be HTML-escaped to &#123; in the generated source. Documented in lib.rs, metadata.rs, and template comment."
  - "MarketInfo(MODE_ASK/BID) over raw Bid/Ask variables everywhere: phalanx-mql4-lint banned_tokens rule is not comment-aware — it rejects Bid/Ask even in MQL4 comments and Tera {# #} blocks. Template and macro files must avoid those tokens entirely, including in documentation comments."
  - "insta promoted to workspace dep: was per-crate pinned at '1.40' in phalanx-mt4-parser and phalanx-scoring. Promoted to workspace.dependencies with json+redactions features for cross-crate consistency. Plan 03-03 also promoted regex to workspace; phalanx-mql4-gen dev-dep updated to workspace = true."
  - "FIXTURES const slice (not insta::glob): plan recommended skipping the glob feature for simplicity. A const &[(&str, &str)] slice iterating directly over (slug, symbol) pairs is simpler, needs no glob feature, and Phase 3.1 extends it by appending entries without harness rewrite."
  - "donchian YAML updated: symbols changed from [XAUUSD, EURUSD] to [XAUUSD, GBPJPY] per TOURN-04 default symbols; parameters replaced with 5 strategy-relevant params (channel_period, atr_period, atr_mult, risk_pct, entry_shift:shift_literal); schema_validation.rs test assertions updated to match."

requirements-completed: [GEN-01, GEN-04, GEN-06, GEN-07, GEN-10]

# Metrics
duration: 13min
completed: 2026-04-20
---

# Phase 3 Plan 02: MQL4 Generator Engine + Donchian Template Summary

**`phalanx-mql4-gen` pure render API (Tera autoescape OFF + metadata header prepended in Rust as Compliance invariant) + real 195-line donchian MQL4 template passing all 4 lint rules + parameterised 8×N snapshot harness (1×N populated: donchian × XAUUSD/GBPJPY)**

## Performance

- **Duration:** 13 min
- **Started:** 2026-04-20T14:46:01Z
- **Completed:** 2026-04-20T14:59:00Z
- **Tasks:** 3
- **Files modified:** 15 (7 created + 8 modified)

## Accomplishments

- `phalanx-mql4-gen` pure crate ships with `render(tera, ctx) -> Result<String>`, `build_tera()` (autoescape OFF), `RenderContext`, `TraderSpec`, `EaMetadata`, `GeneratorError` — 6 behaviour tests + 6 lint integration tests + 1 snapshot test
- `donchian-breakout-baseline.v1.tera` replaces Plan 02-01 placeholder with real 195-line MQL4 body; iHighest/iLowest/iATR all use shift=1; MarketInfo(MODE_ASK/BID) not raw spread variables; passes all 4 phalanx-mql4-lint rules with zero findings
- `_macros.tera` defines shared `risk_block` macro with all GEN-04 + GEN-06 + GEN-07 primitives + sentinel comments for Phase 3.1 backfill reuse
- Metadata header PREPENDED in Rust (not Tera) — the Compliance audit-load-bearing pattern; `SYNTHETIC_CURVE_DISCLAIMER` const is a pub export for grep-audits
- Snapshot harness parameterised over (slug, symbol) from day one; Phase 3.1 backfill appends 7 more slugs to `FIXTURES` without harness rewrite

## Task Commits

Each task was committed atomically:

1. **Task 1: phalanx-mql4-gen crate — RenderContext + render() + metadata header** — `ccb5bae`
2. **Task 2: donchian template body + _macros.tera risk block + methodology YAML + lint integration** — `6eadc5c`
3. **Task 3: parameterised 8×N snapshot harness** — `3bb3a18`

## Files Created/Modified

### Created
- `phalanx/src-tauri/crates/phalanx-mql4-gen/src/context.rs` — RenderContext, TraderSpec, EaMetadata
- `phalanx/src-tauri/crates/phalanx-mql4-gen/src/error.rs` — GeneratorError enum
- `phalanx/src-tauri/crates/phalanx-mql4-gen/src/metadata.rs` — SYNTHETIC_CURVE_DISCLAIMER + emit_header() + compute_trader_spec_fingerprint()
- `phalanx/src-tauri/crates/phalanx-mql4-gen/tests/lint_integration.rs` — 6 lint integration tests (zero findings goal-backward proof)
- `phalanx/src-tauri/crates/phalanx-mql4-gen/tests/snapshot.rs` — parameterised 8×N harness
- `phalanx/src-tauri/crates/phalanx-mql4-gen/tests/snapshots/*.snap` — 2 committed snapshots
- `phalanx/templates/mql4/_macros.tera` — shared risk_block macro

### Modified
- `phalanx/src-tauri/crates/phalanx-mql4-gen/src/lib.rs` — placeholder replaced with real render API + build_tera()
- `phalanx/src-tauri/crates/phalanx-mql4-gen/Cargo.toml` — real deps (sha2, insta workspace, phalanx-mql4-lint, phalanx-methodology)
- `phalanx/src-tauri/Cargo.toml` — insta promoted to workspace dep
- `phalanx/templates/mql4/donchian-breakout-baseline.v1.tera` — placeholder → 195-line real body
- `phalanx/methodologies/donchian-breakout-baseline.v1.yaml` — symbols + 5 params + 2 citations
- `phalanx/src-tauri/crates/phalanx-methodology/tests/schema_validation.rs` — assertions updated

## Decisions Made

**Metadata header PREPENDED in Rust:** `emit_header()` is called AFTER `tera.render()` and the result is prepended to the rendered string. Template authors never see the header; it is impossible for a template to "forget" the disclaimer or mis-format a key. This is the Compliance audit-load-bearing pattern documented in `lib.rs` and `metadata.rs`.

**Tera autoescape explicitly disabled:** `tera.autoescape_on(vec![])` in `build_tera()`. MQL4 uses `{` and `}` for code blocks; HTML escaping would corrupt them. Documented in crate-level doc and code comments.

**MarketInfo over raw spread variables everywhere:** `\bBid\b` and `\bAsk\b` are banned by phalanx-mql4-lint in ALL text (no comment awareness). Templates must use `MarketInfo(Symbol(), MODE_ASK)` and `MarketInfo(Symbol(), MODE_BID)` even in comments. This constraint was discovered when the Tera comment block containing "Bid/Ask" caused lint failures.

**FIXTURES const slice over insta::glob:** Plan recommended skipping the glob feature. A `const &[(&str, &str)]` slice is simpler, no feature flag needed, and Phase 3.1 backfill is just appending slice entries.

**donchian YAML updated for TOURN-04 default symbols:** Changed `[XAUUSD, EURUSD]` → `[XAUUSD, GBPJPY]` per the TOURN-04 requirement for the Phase 3 vertical slice. Updated schema_validation.rs assertions to match.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Test 1 assertion incorrect (starts_with vs first //#phalanx line)**
- **Found during:** Task 1 GREEN phase
- **Issue:** Test asserted `result.starts_with("//#phalanx methodology_id:")` but the header correctly starts with `// SYNTHETIC CURVE —` (the disclaimer). The first `//#phalanx` line is methodology_id.
- **Fix:** Changed assertion to find the first line starting with `//#phalanx` and assert it equals `methodology_id:`.
- **Files modified:** `phalanx-mql4-gen/src/lib.rs`

**2. [Rule 1 - Bug] Test 5 used Tera::new() expecting Err on nonexistent glob**
- **Found during:** Task 1 GREEN phase
- **Issue:** `Tera::new("nonexistent/*.tera")` returns `Ok` (empty Tera) when no files match, not `Err`. The test called `.unwrap_err()` on the Ok result.
- **Fix:** Used `tera.add_raw_template("broken.v1.tera", "{% if %}")` to force a parse error instead.
- **Files modified:** `phalanx-mql4-gen/src/lib.rs`

**3. [Rule 1 - Bug] `MethodologyValidator::new()` doesn't exist**
- **Found during:** Task 2 compilation
- **Issue:** Plan called `MethodologyValidator::new()` but the API is `MethodologyValidator::from_embedded()`.
- **Fix:** Changed to `MethodologyValidator::from_embedded()`.
- **Files modified:** `phalanx-mql4-gen/tests/lint_integration.rs`

**4. [Rule 1 - Bug] Tera comment blocks with Bid/Ask trigger lint**
- **Found during:** Task 2 lint integration test
- **Issue:** The donchian template's Tera `{# #}` comment block contained "Bid/Ask" text. The phalanx-mql4-lint `banned_tokens` rule is not comment-aware — it scans all text including Tera comments. The lint fired even though the comment text is not in the rendered output.
- **Fix:** Rewrote comment text to avoid the banned tokens in both the Tera comment block and the `_macros.tera` header comment.
- **Files modified:** `donchian-breakout-baseline.v1.tera`, `_macros.tera`

**5. [Rule 1 - Bug] schema_validation test assertions hardcoded old YAML structure**
- **Found during:** Task 2 verification (`cargo nextest run -p phalanx-methodology`)
- **Issue:** `sample_validates` test asserted `symbols == ["XAUUSD", "EURUSD"]` and `parameters.len() == 2` from the old YAML. The new YAML has `[XAUUSD, GBPJPY]` and 5 parameters.
- **Fix:** Updated the test assertions to match the new YAML structure.
- **Files modified:** `phalanx-methodology/tests/schema_validation.rs`

---

**Total deviations:** 5 auto-fixed (all Rule 1 — bugs found during implementation)

## Verification Results

1. `cargo nextest run -p phalanx-mql4-gen` — 14 tests pass (6 unit + 6 lint integration + 1 snapshot + 1 proptest)
2. `cargo run -p phalanx-mql4-lint --release -- ../templates/mql4` — exit 0, "scanned 9 template(s), no findings"
3. `cargo nextest run -p phalanx-methodology` — 30 tests pass
4. `cargo insta test -p phalanx-mql4-gen --check` — zero pending snapshots
5. `cargo clippy -p phalanx-mql4-gen -p phalanx-methodology -p phalanx-mql4-lint --all-targets -- -D warnings` — clean
6. `cargo build -p phalanx-mql4-gen -p phalanx-methodology -p phalanx-mql4-lint` — clean

Note: `cargo build --workspace` fails due to Plan 03-03 (parallel plan) adding new `RepositoryError` variants without updating match arms in `phalanx-app`. This is Plan 03-03's scope, not Plan 03-02's. All Plan 03-02 crates build and test clean individually.

## Self-Check

- [x] `phalanx/src-tauri/crates/phalanx-mql4-gen/src/context.rs` — exists
- [x] `phalanx/src-tauri/crates/phalanx-mql4-gen/src/metadata.rs` — exists
- [x] `phalanx/src-tauri/crates/phalanx-mql4-gen/src/error.rs` — exists
- [x] `phalanx/src-tauri/crates/phalanx-mql4-gen/tests/lint_integration.rs` — exists
- [x] `phalanx/src-tauri/crates/phalanx-mql4-gen/tests/snapshot.rs` — exists
- [x] `phalanx/templates/mql4/_macros.tera` — exists
- [x] Commits: ccb5bae, 6eadc5c, 3bb3a18 — all exist in git log

## Self-Check: PASSED

## Next Phase Readiness

- **Plan 03-04 (generate command) READY:** `phalanx-mql4-gen::render()` API is stable; RenderContext shape is frozen; host service can inject Tera instance + call render() + prepend via emit_header() (already done inside render())
- **Phase 3.1 backfill READY:** Snapshot harness accepts new fixtures by appending to FIXTURES const; `_macros.tera` risk_block macro is available for all 7 remaining templates; no harness rewrite needed

---
*Phase: 03-mql4-ea-generator*
*Completed: 2026-04-20*
