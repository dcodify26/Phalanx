---
phase: 02-methodology-tournament-scoring
plan: 01
subsystem: methodology
tags: [methodology-registry, tokio-rwlock, atomic-save, tauri-specta, jsonvalue-wrapper, smc, ict, wyckoff, snr-mtf-tl, bollinger-mr, ema-ribbon, harmonic, schema-frozen]

# Dependency graph
requires:
  - phase: 00-foundation-compliance-gates/00-03
    provides: FROZEN methodology JSON Schema v1 + MethodologyValidator + Methodology model + migrate forward + bundled Donchian sample
  - phase: 01-mt4-htm-ingestion-vertical-slice/01-04
    provides: Lab UI + Tauri command + bindings.ts patterns; tauri-specta builder + AppError-as-string contract
provides:
  - phalanx-methodology crate gains MethodologyRegistry + save_atomic + JsonValue wrapper + IdMismatch/DuplicateId/NotFound errors
  - 7 new starter methodology YAMLs (smc-order-blocks, ict-silver-bullet, malaysian-snr-mtf-tl, wyckoff-spring-upthrust, bollinger-mean-reversion, ema-ribbon-trend, harmonic-bat-pattern); brings bundled total from 1 to 8 (METHOD-07)
  - 7 placeholder .tera templates matching the new YAMLs (Phase 3 GEN-XX fills MQL4 bodies)
  - 4 typed Tauri commands (listMethodologies, getMethodology, saveMethodology, validateMethodologyText) surfaced in bindings.ts; Methodology + Family + Parameter + Citation + RiskHints + Timeframe + ParameterKind + CitationKind + TradesPerMonth + DrawdownPct types exposed to TS
  - AppState.registry: Arc<MethodologyRegistry>; bringup loads at startup via BaseDirectory::Resource
  - methodology_smoke_check expanded to iterate every bundled methodology (1 → 8)
  - tauri.conf.json bundle.resources extended from 4 to 18 entries (1 schema + 8 yaml + 8 tera + 1 sample fixture)
  - Pre-declared infrastructure for Wave 2: services/scoring.rs + services/tournament.rs + commands/scoring.rs + commands/tournament.rs + phalanx-repository::{scores, tournament_seasons, season_transitions, audit_log} placeholder modules; AppError::Scoring + AppError::Tournament variants; SCORING_FORMULA_VERSION pre-declared const
  - 14 new tests (10 from Task 1: 5 registry + 3 editor + 2 helpers; 7 from Task 2: per-starter validation; 4 from Task 3: methodology service smoke); 27/27 phalanx-methodology pass; 187/187 workspace pass
affects: [02-02 (scoring engine — consumes Methodology shape via specta bindings; placeholders pre-declared), 02-03 (tournament engine — same; placeholders pre-declared), 02-04 (Methodology Editor route — consumes the 4 Tauri commands directly), Phase 3 GEN-* (generator consumes the same Methodology shape + the 1:1 .tera binding to fill MQL4 bodies), Phase 4 POOL-* (procedural trader pool draws methodologies from registry)]

# Tech tracking
tech-stack:
  added:
    - "tokio dep added to phalanx-methodology Cargo.toml (workspace; for tokio::sync::RwLock + Mutex)"
    - "specta dep added to phalanx-methodology Cargo.toml (workspace; for #[derive(specta::Type)] on every model struct)"
    - "specta workspace features += `serde_json` (for Vec<serde_json::Value> on Parameter.values; needed for the type-derive even though we override JsonValue's specta::Type impl)"
  patterns:
    - "Async-RwLock+per-id-mutex registry: tokio::sync::RwLock<HashMap<Id, Methodology>> for the shared map + Arc<tokio::sync::Mutex<()>> per-id from a std::sync::Mutex<HashMap<Id, Arc<Mutex>>> get-or-insert. Reads await on the RwLock; saves serialise per-id but proceed in parallel across different ids. Pattern reusable for any future Phase 2/4 in-memory registry that needs concurrent read + serialised per-key write."
    - "JsonValue newtype with custom Serialize/Deserialize round-tripping through a JSON-encoded string at the IPC boundary, plus deserialize_any for YAML structural decoding. Workaround for specta 2.0.0-rc.24's recursive serde_json::Value emission that doesn't define the Value named type in TS bindings. Pattern reusable for any future Rust type that needs `unknown` on the TS side without a real schema."
    - "Atomic temp+sync_all+rename file write via phalanx_methodology::save_atomic. Mirrors migrate::rewrite_file (Plan 00-03) exactly. Pattern locked for any future config/registry/checkpoint write — tmpfile next to target so rename stays atomic on Windows."
    - "Pre-declared shared-file infrastructure for parallel waves: when two future plans both need to add modules to the same lib.rs/mod.rs but otherwise touch disjoint files, the earlier wave drops single-line stub modules + declares them in mod.rs. Later waves OVERWRITE the stub files (full Write, not Edit) without merge conflict. Pattern reusable for any GSD wave coordination."
    - "Schema-author / methodology-author build-time agreement: every starter methodology YAML is include_str!'d in a #[test] that calls validator.validate(). If the schema author drifts the schema OR a methodology author drifts a YAML field, this fires before runtime smoke check. Defense in depth on top of the BaseDirectory::Resource startup smoke check; same pattern as Plan 00-03's sample_validates."
    - "tauri-specta collect_commands![] section markers: append a comment block per plan-section to the macro args so Wave-2-plan additions diff cleanly without touching prior entries. Light convention; load-bearing for parallel wave coordination."

key-files:
  created:
    - phalanx/src-tauri/crates/phalanx-methodology/src/registry.rs
    - phalanx/src-tauri/crates/phalanx-methodology/src/editor.rs
    - phalanx/src-tauri/crates/phalanx-methodology/tests/registry.rs
    - phalanx/src-tauri/crates/phalanx-methodology/tests/editor.rs
    - phalanx/methodologies/smc-order-blocks.v1.yaml
    - phalanx/methodologies/ict-silver-bullet.v1.yaml
    - phalanx/methodologies/malaysian-snr-mtf-tl.v1.yaml
    - phalanx/methodologies/wyckoff-spring-upthrust.v1.yaml
    - phalanx/methodologies/bollinger-mean-reversion.v1.yaml
    - phalanx/methodologies/ema-ribbon-trend.v1.yaml
    - phalanx/methodologies/harmonic-bat-pattern.v1.yaml
    - phalanx/templates/mql4/smc-order-blocks.v1.tera
    - phalanx/templates/mql4/ict-silver-bullet.v1.tera
    - phalanx/templates/mql4/malaysian-snr-mtf-tl.v1.tera
    - phalanx/templates/mql4/wyckoff-spring-upthrust.v1.tera
    - phalanx/templates/mql4/bollinger-mean-reversion.v1.tera
    - phalanx/templates/mql4/ema-ribbon-trend.v1.tera
    - phalanx/templates/mql4/harmonic-bat-pattern.v1.tera
    - phalanx/src-tauri/src/services/methodology.rs
    - phalanx/src-tauri/src/commands/methodology.rs
    - phalanx/src-tauri/src/services/scoring.rs (Wave-2 stub)
    - phalanx/src-tauri/src/services/tournament.rs (Wave-2 stub)
    - phalanx/src-tauri/src/commands/scoring.rs (Wave-2 stub)
    - phalanx/src-tauri/src/commands/tournament.rs (Wave-2 stub)
    - phalanx/src-tauri/crates/phalanx-repository/src/scores.rs (Wave-2 stub)
    - phalanx/src-tauri/crates/phalanx-repository/src/tournament_seasons.rs (Wave-2 stub)
    - phalanx/src-tauri/crates/phalanx-repository/src/season_transitions.rs (Wave-2 stub)
    - phalanx/src-tauri/crates/phalanx-repository/src/audit_log.rs (Wave-2 stub)
    - phalanx/src-tauri/src/tests/methodology.rs
  modified:
    - phalanx/src-tauri/Cargo.toml (specta workspace +serde_json feature)
    - phalanx/src-tauri/crates/phalanx-methodology/Cargo.toml (+tokio + specta deps + tokio dev-dep)
    - phalanx/src-tauri/crates/phalanx-methodology/src/lib.rs (re-exports MethodologyRegistry + save_atomic + JsonValue)
    - phalanx/src-tauri/crates/phalanx-methodology/src/error.rs (+IdMismatch + DuplicateId + NotFound)
    - phalanx/src-tauri/crates/phalanx-methodology/src/model.rs (+specta::Type derive on every struct + JsonValue wrapper)
    - phalanx/src-tauri/crates/phalanx-methodology/tests/schema_validation.rs (+7 starter validations)
    - phalanx/src-tauri/crates/phalanx-repository/src/lib.rs (+ scores, tournament_seasons, season_transitions, audit_log mods)
    - phalanx/src-tauri/src/app_state.rs (+registry: Arc<MethodologyRegistry>)
    - phalanx/src-tauri/src/lib.rs (bringup loads registry; collect_commands! adds 4 methodology commands; smoke check iterates 1→8)
    - phalanx/src-tauri/src/error.rs (+Scoring + Tournament Wave-2 stubs)
    - phalanx/src-tauri/src/commands/mod.rs (+methodology + scoring + tournament mods)
    - phalanx/src-tauri/src/services/mod.rs (+methodology + scoring + tournament mods)
    - phalanx/src-tauri/src/tauri.conf.json (bundle.resources 4 → 18)
    - phalanx/src/ipc/bindings.ts (regenerated by tauri-specta with 4 new commands + 10 new types)

key-decisions:
  - "tokio::sync::RwLock for the inner registry map (not std::sync::RwLock) — the host's Tokio runtime executes Tauri command handlers as async futures; a std::sync::RwLock::read from inside an async handler would block the worker thread. Per RESEARCH §Pattern 1 + §Pitfall 7."
  - "Per-id save mutex map lives behind a std::sync::Mutex (cheap blocking — held only long enough to clone an Arc<tokio::sync::Mutex>). Outer-blocking + inner-async is correct because no .await happens while the outer is held."
  - "Save flow per-id mutex serialises concurrent saves of the SAME methodology; saves of DIFFERENT methodologies proceed in parallel. RESEARCH §Pitfall 7."
  - "Id-mismatch defense: methodology.id (in YAML body) MUST equal route id argument or save fails with MethodologyError::IdMismatch. Prevents the editor from accidentally renaming a methodology by changing the id: field — that would create a duplicate file shadow."
  - "JsonValue newtype with custom Serialize/Deserialize round-tripping through a JSON-encoded string at the IPC wire. Required workaround: specta 2.0.0-rc.24 emits recursive `Value`/`Vec<Value>` references for serde_json::Value but doesn't define the `Value` named type in TS bindings → broke pnpm tsc --noEmit. JsonValue's deserialize_any visitor preserves the structural YAML decoding path (visit_bool/i64/f64/seq/map all work)."
  - "skip_serializing_if dropped from every Option<*> field on Methodology + nested structs. specta 2.0.0-rc.24's unified mode rejects conditional omission (`apply_phases` would be needed). Optional fields now serialise as `null` instead of being omitted — slight wire bloat, no semantic change."
  - "Wave-2-coordination via pre-declared placeholder files. Plans 02-02 + 02-03 OVERWRITE the placeholders with full Write (not Edit) — no merge conflict because the placeholder content is single-line stubs. Both plans depend on this pattern; documented in 02-02-PLAN.md and 02-03-PLAN.md per the iter-3 plan-checker feedback."
  - "collect_commands![] inside lib.rs::build_specta_builder() is a SHARED file Wave-2 plans both extend. Plan 02-01 added a section comment block in the macro args; Plans 02-02/03 will append within the same block in their commits, preserving prior order."
  - "specta workspace dep features += `serde_json` (was just `derive`, `chrono`, `rust_decimal`). Required so Methodology can derive specta::Type even with the JsonValue wrapper — the wrapper itself doesn't use the feature, but adding `#[derive(specta::Type)]` to Parameter forced the feature flag during compile inference."
  - "Smoke check (lib.rs::methodology_smoke_check) STAYS in place after registry wiring. Runs BEFORE AppState construction in the bringup ordering (the smoke check is a fail-loud sentinel against bundled-resource regression); the registry's own load pass at startup is the second defense layer (validates the same files via the typed registry path)."
  - "Methodologies authored with NO fabricated quotes per HOF-04 spirit. Citations point to Investopedia / Wikipedia / official author sites only (Bollinger.com for BB; Inner Circle Trader's official YouTube channel for ICT/SMC; HarmonicTrader.com for the Bat pattern). Real-name attribution stays general and avoids quotation."
  - "Each starter declares ≤5 free parameters by design (TOURN-08 default cap — methodologies needing more parameters require explicit override flag at submission)."
  - "Each starter declares risk_hints with expected_trades_per_month + expected_drawdown_pct so Phase 2's scoring engine can flag overfit canaries (methodologies that out-perform their risk profile)."
  - "Test for methodology service uses the registry-direct path (not real Tauri State<AppState>) following the Plan 05 onboarding test pattern — instantiating Tauri AppState in a test is more ceremony than payoff. The command bodies are 5-line wrappers; the real risk lives in the validator + the per-id mutex + the atomic-write path, all of which are exercised."

patterns-established:
  - "Async registry pattern: tokio::sync::RwLock<HashMap<Id, T>> for shared reads + Arc<tokio::sync::Mutex<()>> per-id from a std::sync::Mutex<HashMap<Id, Arc<Mutex>>> get-or-insert lookup. Reads await on the RwLock; per-id writes serialise but cross-id writes proceed in parallel. Reusable for any Phase 2+ in-memory registry (Plan 02-03 may use this for the season state machine cache)."
  - "Atomic file write helper as a primitive in the validator crate: tmpfile + sync_all + rename. phalanx_methodology::save_atomic mirrors migrate::rewrite_file. Reusable for any future config/checkpoint persistence."
  - "Wave coordination via pre-declared placeholder files: when two future plans both need to add modules to a shared mod.rs but otherwise touch disjoint files, the earlier wave drops single-line stub modules + declares them upstream. Later waves OVERWRITE the stub files via full Write. No merge conflict because placeholder content is uniform."
  - "JsonValue wire-format newtype: custom Serialize/Deserialize round-trips serde_json::Value through a JSON-encoded String at the IPC boundary while preserving structural YAML decoding via deserialize_any. Pattern reusable any time specta's TS emission of a recursive type is broken."
  - "tauri-specta collect_commands![] sectioning via comment markers: append `// ── Plan XX-YY (REQ-IDs) ─────` blocks above each plan's commands so future plans can append to the right slot without diffing into prior plans' lines. Coordination convention for any wave with multiple parallel plans extending the same macro."
  - "Schema-author + methodology-author build-time agreement: every bundled methodology gets its own #[test] that include_str!'s the YAML and validates. Build fires loudly on any drift between schema rules and YAML body. Pattern reusable for any future fixture-validates-against-frozen-contract test surface."

requirements-completed: [METHOD-01, METHOD-02, METHOD-03, METHOD-04, METHOD-05, METHOD-06, METHOD-07]

# Metrics
duration: ~80min
completed: 2026-04-20
---

# Plan 02-01 Summary

**Methodology registry crate, in-app editor backend, 8-strong starter library, and 4 typed Tauri commands — Phase 2's architectural keystone is in place. The frozen Plan 00-03 schema now backs a runtime-loadable + reload-on-save registry; Plan 02-04's Methodology Editor route consumes 4 typed commands; Plans 02-02/02-03 unblocked via pre-declared infrastructure stubs.**

## Performance

- **Duration:** ~80 min (single agent, three atomic commits)
- **Started:** 2026-04-20 (autopilot run 20260419-221845, immediately after Plans 02-01 docs landed)
- **Completed:** 2026-04-20
- **Tasks:** 3 / 3
- **Files created:** 30 (7 YAML + 7 tera + 16 Rust source/test/stub files)
- **Files modified:** 14
- **Commits:** 3 atomic (one per task)

## Accomplishments

**METHOD-01..07 satisfied** end-to-end at the data + IPC layer:

- **METHOD-01 + METHOD-04**: `MethodologyRegistry` loads every `*.v1.yaml` from `phalanx/methodologies/` into an `Arc<RwLock<HashMap>>` at app startup; explicit `reload()` after the editor saves.
- **METHOD-02**: schema FROZEN at v1 — `_schema.v1.json` UNTOUCHED in this plan; `migrate_to_current` shape preserved from Plan 00-03.
- **METHOD-03**: every starter methodology declares the full schema field set (name, family, description, symbols, timeframes, parameters, template, citations, risk_hints).
- **METHOD-05**: `MethodologyError::SchemaViolation(Vec<String>)` carries pre-formatted `at <json-pointer>: <reason>` strings — actionable error messages with offending field locations. Verified against bad-fixture tests.
- **METHOD-06**: 4 typed Tauri commands (list / get / save / validate) backed by per-id mutex + atomic temp+rename + reload. The save flow exactly matches RESEARCH §"Code Examples" Example 4.
- **METHOD-07**: bundled library expands from 1 → 8 starter methodologies — every one validates against the frozen schema at build time AND at startup.

**3 atomic commits — one per task:**

1. **Task 1: MethodologyRegistry + atomic save in phalanx-methodology** — `dfc5daf`
2. **Task 2: 7 starter methodology YAMLs + placeholder .tera + smoke check** — `67f9d34`
3. **Task 3: wire registry into AppState + 4 Tauri commands + Wave 2 stubs** — `7f04cca`

**Test surface:**

| Layer | Count | Detail |
|---|---|---|
| `phalanx-methodology` (crate) | 27/27 | 10 baseline (Plan 00-03) + 5 registry + 3 editor + 2 helpers + 7 per-starter validations |
| `phalanx-app` host (incl. integration `tests/methodology.rs`) | 4/4 | service smoke (registry loads fixtures, atomic save+reload, validate returns SchemaViolation, id mismatch surfaces IdMismatch via AppError) |
| Workspace total | 187/187 | was 166 before plan; +21 net new |
| Frontend Vitest | 38/38 | no regressions |

**Toolchain checks:**
- `cargo build --workspace` → clean
- `cargo nextest run --workspace` → 187/187 pass + 2 skipped
- `cargo clippy --workspace --all-targets -- -D warnings` → clean
- `pnpm tsc --noEmit` → clean
- `pnpm vitest run` → 38/38 pass
- `cargo run --bin bindings` → regenerates `phalanx/src/ipc/bindings.ts` with 4 new commands + 10 new type definitions

## Task Commits

Each task committed atomically on `autopilot/20260419-221845`:

1. **Task 1: MethodologyRegistry + atomic save in phalanx-methodology** — `dfc5daf` (feat)
2. **Task 2: 7 starter methodology YAMLs + placeholder .tera + smoke check** — `67f9d34` (feat)
3. **Task 3: wire registry into AppState + 4 Tauri commands + Wave 2 stubs** — `7f04cca` (feat)

## Files Created / Modified

### Methodology crate (Task 1)
- `phalanx-methodology/src/registry.rs` (created, ~180 lines) — `MethodologyRegistry` with tokio RwLock + per-id save mutex map.
- `phalanx-methodology/src/editor.rs` (created, ~50 lines) — `save_atomic` helper.
- `phalanx-methodology/src/error.rs` (modified) — added `IdMismatch`, `DuplicateId`, `NotFound` variants.
- `phalanx-methodology/src/model.rs` (modified) — `#[derive(specta::Type)]` on every struct; `JsonValue` wrapper added with custom Serialize/Deserialize + specta::Type defer-to-String impl; `skip_serializing_if` dropped from Options.
- `phalanx-methodology/src/lib.rs` (modified) — re-exports `MethodologyRegistry`, `save_atomic`, `JsonValue`.
- `phalanx-methodology/Cargo.toml` (modified) — added `tokio` + `specta` deps, `tokio` dev-dep.
- `phalanx-methodology/tests/registry.rs` (created) — 7 tests.
- `phalanx-methodology/tests/editor.rs` (created) — 3 tests.
- `phalanx/src-tauri/Cargo.toml` (modified) — `specta` workspace features += `serde_json`.

### Starter methodologies + bundle (Task 2)
- 7 new `phalanx/methodologies/*.v1.yaml` files.
- 7 new `phalanx/templates/mql4/*.v1.tera` placeholder templates.
- `phalanx/src-tauri/src/tauri.conf.json` (modified) — `bundle.resources` 4 → 18 entries.
- `phalanx/src-tauri/src/lib.rs::methodology_smoke_check` (modified) — iterates every bundled methodology + asserts every template exists.
- `phalanx-methodology/tests/schema_validation.rs` (modified) — 7 new per-starter validation tests + shared `assert_starter_methodology_valid` helper.

### AppState wiring + commands + service (Task 3)
- `phalanx-app/src/app_state.rs` (modified) — `pub registry: Arc<MethodologyRegistry>` field added.
- `phalanx-app/src/lib.rs` (modified) — `bringup` loads registry via `BaseDirectory::Resource`; `collect_commands![]` adds 4 methodology commands.
- `phalanx-app/src/services/methodology.rs` (created) — list / get / save / validate with per-id mutex + atomic write + reload.
- `phalanx-app/src/commands/methodology.rs` (created) — 4 typed Tauri commands.
- `phalanx-app/src/services/mod.rs` + `commands/mod.rs` (modified) — declare new modules + Wave-2 placeholders.
- `phalanx-app/src/error.rs` (modified) — `Scoring(String)` + `Tournament(String)` Wave-2 stub variants.
- `phalanx-app/src/tests/methodology.rs` (created) — 4 service smoke tests.
- 6 Wave-2 placeholder files (services/scoring.rs + services/tournament.rs + commands/scoring.rs + commands/tournament.rs + 4 phalanx-repository placeholder modules).
- `phalanx-repository/src/lib.rs` (modified) — declares `scores`, `tournament_seasons`, `season_transitions`, `audit_log` modules.
- `phalanx/src/ipc/bindings.ts` (regenerated) — 4 new typed commands + 10 new typed structs.

## Decisions Made

See `key-decisions:` in the frontmatter for the full list. Highlights:

1. **`tokio::sync::RwLock` over `std::sync::RwLock`** — the host's Tokio runtime executes Tauri command handlers as async; a std lock from an async handler blocks the worker. RESEARCH §Pattern 1 + §Pitfall 7.
2. **Per-id save mutex serialises same-id saves; cross-id saves run in parallel** — the outer `std::sync::Mutex<HashMap<Id, Arc<tokio::sync::Mutex>>>` is held only long enough to clone the inner Arc out; no `.await` happens while the outer is held.
3. **Id-mismatch defense in the save path** — the YAML body's `id:` MUST equal the route argument or save fails with `MethodologyError::IdMismatch`. Prevents an editor rename from accidentally creating a duplicate-file shadow.
4. **`JsonValue` newtype** — works around specta 2.0.0-rc.24's recursive `serde_json::Value` emission that breaks `pnpm tsc --noEmit`. Custom Serialize/Deserialize round-trips through a JSON-encoded string at the IPC wire while `deserialize_any` preserves the structural YAML path.
5. **`skip_serializing_if` dropped from every `Option<*>`** — specta's unified mode rejects conditional omission. Optional fields serialise as `null`; slight wire bloat, no semantic change.
6. **Wave-2 coordination via pre-declared placeholder files** — Plans 02-02/03 OVERWRITE the placeholders via full Write (not Edit). No merge conflict because placeholder content is single-line stubs.
7. **Smoke check stays in place after registry wiring** — runs BEFORE AppState construction in bringup ordering; registry's own load pass is the second defense layer.
8. **Methodologies authored with no fabricated quotes per HOF-04 spirit** — citations point to Investopedia / Wikipedia / official author sites only.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 — Blocking] specta `serde_json::Value` emission produced unresolved TS types**
- **Found during:** Task 3 (post-build, `cargo run --bin bindings` then `pnpm tsc --noEmit`)
- **Issue:** `pnpm tsc --noEmit` failed with `error TS2304: Cannot find name 'Value'` and `Cannot find name 'Vec'` on `src/ipc/bindings.ts:440-443`. specta's built-in `serde_json::Value` impl emits a recursive enum referencing `Value` + `Vec<Value>` but doesn't define `Value` as a named exported type. Plan 02-01 listed serde_json::Value as the type to derive specta::Type on; the plan-checker missed this specta limitation.
- **Fix:** Replaced `serde_json::Value` field types on `Parameter::default` + `Parameter::values` with a new `JsonValue` newtype wrapper. Custom `Serialize` round-trips through a JSON-encoded string (`serde_json::to_string`); custom `Deserialize` uses `deserialize_any` so the YAML loader path (which calls `from_str` then `from_value`) preserves structural decoding (visit_bool / visit_i64 / visit_f64 / visit_seq / visit_map all wired). `specta::Type` impl delegates to `<String as specta::Type>::definition`. Wire shape is now `default: string` + `values: string[]` on the TS side; the Form mode parses via `JSON.parse` after consulting the sibling `kind:` field.
- **Files modified:** `phalanx-methodology/src/model.rs`, `phalanx-methodology/src/lib.rs`.
- **Verification:** All 27 phalanx-methodology tests pass; 187/187 workspace; `pnpm tsc --noEmit` clean; `bindings.ts` shows `default: string`.
- **Committed in:** `7f04cca` (Task 3 commit).

**2. [Rule 3 — Blocking] specta `skip_serializing_if` rejection**
- **Found during:** Task 3 (`cargo run --bin bindings`)
- **Issue:** First bindings export attempt failed with `Specta Serde validation failed for command 'list_methodologies' result: Invalid phased type usage at 'Methodology_Serialize.risk_hints': skip_serializing_if requires apply_phases because unified mode cannot represent conditional omission`.
- **Fix:** Dropped `#[serde(default, skip_serializing_if = "Option::is_none")]` → `#[serde(default)]` on every Option field across `Methodology`, `Parameter`, `Citation`, `RiskHints`, `TradesPerMonth`, `DrawdownPct`. Optional fields now wire as `null` instead of being omitted — slight wire bloat, no semantic change for the editor.
- **Files modified:** `phalanx-methodology/src/model.rs`.
- **Verification:** Bindings regen cleanly; tests still pass.
- **Committed in:** `7f04cca` (Task 3 commit).

**3. [Rule 4 — Quality] clippy `doc_lazy_continuation` on multi-line module docs**
- **Found during:** Task 3 (`cargo clippy --all-targets -- -D warnings`)
- **Issue:** Two multi-line `//!` doc comment paragraphs in `editor.rs` and `services/tournament.rs` triggered `clippy::doc_lazy_continuation` because rustdoc interpreted the second paragraph line as a list continuation rather than a new paragraph.
- **Fix:** Split into separate paragraphs by inserting a blank `//!` line between them.
- **Files modified:** `phalanx-methodology/src/editor.rs`, `phalanx-app/src/services/tournament.rs`, `phalanx-app/src/tests/methodology.rs`.
- **Verification:** `cargo clippy --workspace --all-targets -- -D warnings` clean.
- **Committed in:** `7f04cca` (Task 3 commit).

**4. [Rule 4 — Quality] `MethodologyRegistry` missing `Debug` impl broke `expect_err`**
- **Found during:** Task 1 (`cargo nextest run -p phalanx-methodology`)
- **Issue:** `tests/registry.rs::load_from_dir_rejects_directory_with_duplicate_ids` failed to compile because `Result::<MethodologyRegistry, _>::expect_err(...)` requires `Debug` on the Ok type. `MethodologyValidator` wraps `jsonschema::JSONSchema` which doesn't derive Debug, so a blanket `#[derive(Debug)]` on the registry isn't possible.
- **Fix:** Added a manual `impl std::fmt::Debug for MethodologyRegistry` that prints `dir` + uses `finish_non_exhaustive()` for the rest. Sufficient for the panic message that `expect_err` would emit.
- **Files modified:** `phalanx-methodology/src/registry.rs`.
- **Verification:** All 7 registry tests pass.
- **Committed in:** `dfc5daf` (Task 1 commit).

---

**Total deviations:** 4 auto-fixed (3 blocking, 1 quality)
**Impact on plan:** All four were necessary for the test/build/typecheck to pass; none changed the plan's intent. The `JsonValue` workaround is the most semantically significant — the editor will need a `JSON.parse` call on `parameter.default` / `parameter.values[]` rather than directly using the value as a `serde_json::Value`-typed shape. Plan 02-04 documentation should note this.

## Issues Encountered

1. **specta serde_json::Value recursion** — see deviation #1. Workaround in place; documented in `JsonValue` doc comment.
2. **specta skip_serializing_if rejection** — see deviation #2. Dropped the directive; semantic delta is null-instead-of-omit on optional fields.
3. **specta DataType::Unknown doesn't exist** — explored as a workaround for #1; not viable. Settled on String delegation in JsonValue.
4. **CRLF/LF git warnings on every commit** — same Windows working-copy warning as all prior plans. Cosmetic; auto-converted at commit time.

No regressions, no work lost; commits are linear and atomic.

## Verification

| Check | Result |
|-------|--------|
| `cargo build --workspace` | Clean |
| `cargo nextest run -p phalanx-methodology` | 27/27 pass (was 10 before plan; +17) |
| `cargo nextest run --workspace` | 187/187 pass + 2 skipped (was 166 before plan; +21) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Clean |
| `cargo run --bin bindings` | Regenerated `phalanx/src/ipc/bindings.ts` cleanly |
| `pnpm tsc --noEmit` (in phalanx/) | Clean |
| `pnpm vitest run` (in phalanx/) | 38/38 pass (no regressions) |
| Schema file present + frozen | `_schema.v1.json` UNTOUCHED |
| 8 methodologies bundled | ✓ — 1 (Plan 00-03) + 7 new |
| 8 .tera templates bundled | ✓ — 1 (Plan 00-03) + 7 new |
| `tauri.conf.json bundle.resources` lists all 18 | ✓ |
| Each methodology declares ≤5 free parameters | ✓ — asserted in `assert_starter_methodology_valid` helper |
| Each methodology declares at least one citation | ✓ |
| 4 Tauri commands surfaced in bindings.ts | ✓ — `listMethodologies`, `getMethodology`, `saveMethodology`, `validateMethodologyText` |
| Methodology + 9 sub-types exposed in bindings.ts | ✓ — Methodology, Family, Parameter, Citation, RiskHints, Timeframe, ParameterKind, CitationKind, TradesPerMonth, DrawdownPct |
| AppState carries `registry: Arc<MethodologyRegistry>` | ✓ |
| Smoke check iterates every bundled methodology | ✓ — logs `"methodology smoke check passed for {n} bundled methodologies"` |
| Pre-declared infrastructure for Wave 2 plans | ✓ — 6 placeholder files (services/scoring + services/tournament + commands/scoring + commands/tournament + scoring + tournament + phalanx-repository::{scores, tournament_seasons, season_transitions, audit_log}) + AppError variants |

## Next Plan Readiness

**Plans 02-02 + 02-03 (Wave 2) unblocked:**

- `services/scoring.rs` and `services/tournament.rs` are placeholder stubs ready for Wave 2 to OVERWRITE via full Write (not Edit). Plans 02-02/03 should:
  1. Write the full module body in their own commits.
  2. Append their Tauri commands to the `collect_commands![]` block in `lib.rs::build_specta_builder()` — there's a Plan 02-01 marker comment block above the methodology section showing the convention.
  3. Use `AppError::Scoring(String)` / `AppError::Tournament(String)` for errors (already declared).
  4. Use `phalanx-repository::{scores, tournament_seasons, season_transitions, audit_log}` modules — placeholders already declared in `phalanx-repository/src/lib.rs`.

- The `Methodology` shape is locked at the wire format and surfaces in `bindings.ts`. Both Wave 2 plans consume `Methodology` for their typed payloads (e.g. scoring's `score_methodology(methodology_id)` type signature).

- `JsonValue` IPC convention: `parameter.default` and `parameter.values[]` arrive on the TS side as `string` (JSON-encoded). The editor's Form mode (Plan 02-04) parses via `JSON.parse` keyed on the sibling `kind:` field. Wave 2 plans don't need to handle this directly — they consume `Methodology` server-side where the wrapper is transparent (`.0` field gets the inner `serde_json::Value`).

- `SCORING_FORMULA_VERSION = 1` const pre-declared in `services/scoring.rs` for cross-Wave-2 reference; Plan 02-02 should keep this as `1` (the formula doesn't change in v1) and propagate it to the `scores` table column.

**Plan 02-04 (Wave 3) unblocked:**

- The 4 Tauri commands (`listMethodologies`, `getMethodology`, `saveMethodology`, `validateMethodologyText`) are typed and ready to consume from `phalanx/src/methodology/` route module.
- `JsonValue` wire format note: `parameter.default` is a JSON-encoded string in the bindings; the editor must `JSON.parse` it before binding to a Form mode input. Conversely, when saving, the editor must `JSON.stringify` the input value before invoking `saveMethodology(id, yaml_text)` — but only inside the YAML body it constructs (the YAML serialiser handles the stringification automatically when the editor builds the YAML from a typed Form-mode object).

**Phase 3 + 4 readiness notes:**
- 1:1 methodology-to-template binding contract preserved exactly per Plan 00-03; Phase 3 GEN-XX fills the placeholder .tera bodies.
- Phase 4 POOL trader pool draws from the same registry; can call `state.registry.list().await` directly.

---

*Phase: 02-methodology-tournament-scoring*
*Completed: 2026-04-20*
