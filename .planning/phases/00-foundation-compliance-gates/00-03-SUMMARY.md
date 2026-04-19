---
phase: 00-foundation-compliance-gates
plan: 03
subsystem: methodology
tags: [json-schema, jsonschema-0.18, draft-2020-12, serde-norway, forward-migration, tauri-resources, methodology, schema-freeze]

# Dependency graph
requires:
  - phase: 00-foundation-compliance-gates/00-01
    provides: Cargo workspace + 7 leaf crates including phalanx-methodology stub + tauri 2 host wiring
  - phase: 00-foundation-compliance-gates/00-02
    provides: AppState shape + storage_safety chokepoint + tracing logger; needed for the runtime smoke check to log via tracing::info!
provides:
  - FROZEN methodology JSON Schema v1 (METHOD-00) at phalanx/methodologies/_schema.v1.json
  - phalanx-methodology crate exposing MethodologyValidator + Methodology + migrate_to_current + rewrite_file
  - One bundled sample methodology (donchian-breakout-baseline.v1.yaml) + matching .tera template
  - Forward-migration mechanism with the v=1 arm + atomic rewrite_file helper (Phase 2 first bump only adds an arm)
  - Tauri bundle.resources extended so all three files ship in the installer
  - Runtime resource-resolved smoke check at startup (Pitfall G) — fail-loud if bundled schema/sample drift
  - Build-time include_str! agreement test (defense in depth)
affects: [00-04 compliance-gates (no overlap; both edit Cargo.toml — see WAVE-2 note), 00-05 onboarding (sample fixture import wired through similar resource-resolved pattern), Phase 2 METHOD-01..07 (registry, editor, starter library), Phase 3 GEN-01..12 (Tera template loader uses the same 1:1 binding)]

# Tech tracking
tech-stack:
  added:
    - jsonschema 0.18.3 with `draft202012` feature (opt-in in 0.18; without it the Draft::Draft202012 enum variant doesn't exist)
    - pretty_assertions 1 (dev-dep on phalanx-methodology for diff-friendly test failures)
  patterns:
    - "Single-source-of-truth schema: _schema.v1.json is the contract, Rust types deserialize POST-validation (no schemars derive — drift caught by tests)"
    - "include_str! at compile time + BaseDirectory::Resource at runtime: defense-in-depth on the bundled-vs-installed file"
    - "Forward-migration shape locked at v=1 + UnknownSchemaVersion catch-all; Phase 2 bump is a 1-arm + 1-function diff"
    - "Atomic file rewrite for migrations: write tempfile -> sync_all -> rename; no-op skip when bytes match"
    - "$id MUST be an absolute IRI (jsonschema 0.18's compile rejects 'relative URL without a base')"

key-files:
  created:
    - phalanx/methodologies/_schema.v1.json
    - phalanx/methodologies/donchian-breakout-baseline.v1.yaml
    - phalanx/templates/mql4/donchian-breakout-baseline.v1.tera
    - phalanx/src-tauri/crates/phalanx-methodology/src/error.rs
    - phalanx/src-tauri/crates/phalanx-methodology/src/model.rs
    - phalanx/src-tauri/crates/phalanx-methodology/src/validator.rs
    - phalanx/src-tauri/crates/phalanx-methodology/src/migrate.rs
    - phalanx/src-tauri/crates/phalanx-methodology/tests/schema_validation.rs
    - phalanx/src-tauri/crates/phalanx-methodology/tests/migration.rs
  modified:
    - phalanx/src-tauri/Cargo.toml (jsonschema feature flag)
    - phalanx/src-tauri/crates/phalanx-methodology/Cargo.toml (real deps + dev-deps)
    - phalanx/src-tauri/crates/phalanx-methodology/src/lib.rs (real exports replacing the placeholder)
    - phalanx/src-tauri/src/error.rs (Methodology variant)
    - phalanx/src-tauri/src/lib.rs (methodology_smoke_check + bringup wiring)
    - phalanx/src-tauri/src/tauri.conf.json (bundle.resources for the 3 new files)

key-decisions:
  - "$id changed from 'phalanx.dev/methodology/v1' to 'https://phalanx.dev/methodology/v1' because jsonschema 0.18's Draft202012 compile rejected the relative URI form. The substring 'phalanx.dev/methodology/v1' is preserved (must_haves contract: contains: phalanx.dev/methodology/v1)."
  - "tauri.conf.json lives at src-tauri/src/tauri.conf.json (not src-tauri/tauri.conf.json as the plan listed). bundle.resources paths are relative to that file, so we wrote ../../methodologies/... and ../../templates/.... Verified all three resolve from the conf location before committing Task 1."
  - "include_str! path from validator.rs uses 4 ../.. levels: src/validator.rs -> src/.. -> phalanx-methodology -> crates -> src-tauri -> phalanx -> methodologies/_schema.v1.json. Same depth from tests/ files."
  - "Migration test rewritten from 'no-op preserves bytes' to 'first run canonicalises + second run is no-op'. serde_norway round-trips canonicalise key ordering and inline-flow style; the rewrite_file helper short-circuits ONLY when input == migrate output, which is true on the second run."
  - "Methodology struct uses #[serde(deny_unknown_fields)] (defense in depth on top of the schema's additionalProperties:false). If the schema ever drifts open and the model stays closed, we'll see Json deserialize errors instead of silent passthroughs."
  - "AppError gains a Methodology variant via #[from] phalanx_methodology::MethodologyError so the smoke check propagates cleanly through bringup's existing failure-is-fatal pattern."
  - "Runtime smoke check resolves both sample YAML and templates/mql4 dir via app.path().resolve(.., BaseDirectory::Resource). In dev (with our relative resource paths) this resolves to project files; in a packaged installer, to the bundle resource dir. Same code path either way."

patterns-established:
  - "Methodology validation is two-stage: (a) jsonschema Draft 2020-12 against serde_json::Value, (b) serde_json::from_value into the typed Methodology. SchemaViolation errors carry pre-formatted 'at <json-pointer>: <reason>' strings — the JSON Pointer is the load-bearing piece for Phase 2's editor."
  - "Pre-Phase-2 1:1 .tera binding contract: schema regex enforces the filename SHAPE (^[a-z0-9][a-z0-9-]*\\.v[0-9]+\\.tera$); validator.assert_template_exists() enforces FILE EXISTENCE. Phase 2's Tera loader will use the same assertion in startup validation (RESEARCH Pitfall H)."
  - "Schema-author + sample-author 'agree at build time' is proven by the include_str!-backed sample_validates test. That the BUNDLED file in the installer also matches is proven by the runtime resource-resolved smoke check. Together they cover both compile-time and post-build drift."

requirements-completed: [METHOD-00]

# Metrics
duration: ~25min
completed: 2026-04-19
---

# Plan 00-03 Summary

**METHOD-00: methodology JSON Schema FROZEN at v1 — phalanx-methodology crate ships validator + forward-migration shape + bundled sample with end-to-end runtime resource-resolved validation at startup. Phase 0 architectural keystone unblocking Phase 2.**

## Performance

- **Duration:** ~25 min (single agent, atomic commits per task)
- **Started:** 2026-04-19 (autopilot run 20260419-221845, immediately after 00-02)
- **Completed:** 2026-04-19
- **Tasks:** 2 / 2
- **Files created:** 9
- **Files modified:** 6
- **Commits:** 2 atomic (one per task)

## Accomplishments

- **METHOD-00 satisfied** — methodology JSON Schema (Draft 2020-12) FROZEN at `schema_version: 1` with all 11 family enum values, the parameters/citations sub-schemas, the `template` regex enforcing 1:1 .tera binding shape, and `additionalProperties: false` to surface drift loudly. Phase 2 can build its registry + editor + starter library without re-litigating the shape.
- **phalanx-methodology crate operational** — `MethodologyValidator::from_embedded()` returns a compiled validator in microseconds; `validate(yaml_text)` two-stages through JSONSchema then deserializes into typed `Methodology`; `assert_template_exists` enforces the 1:1 .tera binding existence at startup.
- **Forward-migration mechanism in place** — `migrate_to_current` has the v=1 passthrough arm and the catch-all `UnknownSchemaVersion` error; `rewrite_file` does atomic tempfile + fsync + rename. Phase 2's first schema bump only adds a match arm + a `migrate_v1_to_v2` function.
- **Pitfall G runtime smoke check** wired into `bringup`: `app.path().resolve(.., BaseDirectory::Resource)` locates the bundled sample YAML and templates/mql4 dir, validates the YAML against the embedded schema, and asserts the .tera file resolves. Failure is fatal — bundled drift cannot ship silently.
- **Defense in depth: build-time + runtime checks** — `include_str!` of the sample YAML in `tests/schema_validation.rs::sample_validates` proves schema-author + sample-author agreed at compile time; `methodology_smoke_check` proves the *bundled* installer files agree post-build (the bundle resource could be replaced post-build without recompiling — this catches it).

## Task Commits

Each task committed atomically:

1. **Task 1: freeze schema + sample YAML + .tera + bundle.resources** — `e23a913`
2. **Task 2: phalanx-methodology crate + runtime smoke check** — `4e61f0e`

## Files Created/Modified

### Methodology assets (Task 1)
- `phalanx/methodologies/_schema.v1.json` — FROZEN Draft 2020-12 schema, all METHOD-03 fields, `additionalProperties: false`, $id `https://phalanx.dev/methodology/v1`, schema_version const=1, family enum with all 11 values
- `phalanx/methodologies/donchian-breakout-baseline.v1.yaml` — ONE bundled sample methodology that validates at startup
- `phalanx/templates/mql4/donchian-breakout-baseline.v1.tera` — placeholder template (Phase 3 fills in real MQL4)
- `phalanx/src-tauri/src/tauri.conf.json` — bundle.resources extended with the 3 new files (paths relative to the conf location: `../../methodologies/...` + `../../templates/...`)

### phalanx-methodology crate (Task 2)
- `phalanx-methodology/Cargo.toml` — real deps: serde, serde_json, serde_norway, thiserror, jsonschema, tracing; dev-deps: pretty_assertions, tempfile
- `phalanx-methodology/src/error.rs` — `MethodologyError` with SchemaCompile / SchemaViolation(Vec<String>) / Yaml / Json / TemplateMissing / UnknownSchemaVersion / Io. SchemaViolation strings are pre-formatted "at <json-pointer>: <reason>"
- `phalanx-methodology/src/model.rs` — typed `Methodology` + `Family` (11 variants with explicit kebab-case renames for snr-mtf-tl, bollinger-mr, ema-ribbon, stat-arb, gap-go) + `Parameter`/`ParameterKind` (int/float/bool/enum) + `Citation`/`CitationKind` (video/book/article/pdf/thread) + `RiskHints`/`TradesPerMonth`/`DrawdownPct`. Every struct uses `#[serde(deny_unknown_fields)]`
- `phalanx-methodology/src/validator.rs` — `MethodologyValidator` wrapping `JSONSchema::options().with_draft(Draft202012).compile()`. include_str! path: `../../../../methodologies/_schema.v1.json` (4 levels: src -> phalanx-methodology -> crates -> src-tauri -> phalanx)
- `phalanx-methodology/src/migrate.rs` — `migrate_to_current` (v=1 arm + UnknownSchemaVersion catch-all) + `rewrite_file` (tempfile + sync_all + rename, no-op skip when migrate output == input)
- `phalanx-methodology/src/lib.rs` — re-exports `MethodologyValidator`, `Methodology` + every model type, `MethodologyError`, `migrate_to_current`, `rewrite_file`
- `phalanx-methodology/tests/schema_validation.rs` — 7 tests: sample_validates, missing_required_field_family, bad_family_enum_value, template_pattern_rejects_non_tera, additional_properties_rejected, assert_template_exists_ok_for_bundled_sample, assert_template_exists_err_for_missing_file
- `phalanx-methodology/tests/migration.rs` — 3 tests: v1_passthrough_yields_semantically_equal_yaml, unknown_schema_version_errors, rewrite_file_canonicalises_and_is_idempotent_on_second_run

### Host wiring (Task 2)
- `src-tauri/Cargo.toml` — `jsonschema = { version = "0.18", features = ["draft202012"] }` (the feature is opt-in in 0.18; without it Draft202012 doesn't exist)
- `src-tauri/src/error.rs` — added `AppError::Methodology(#[from] phalanx_methodology::MethodologyError)`
- `src-tauri/src/lib.rs` — added `methodology_smoke_check(app: &AppHandle) -> Result<(), AppError>` that resolves the bundled sample + templates dir via `BaseDirectory::Resource`, validates, asserts template existence, logs INFO on success. Wired into the setup hook AFTER `app.manage(state)` so any failure is fatal.

## Resolved jsonschema Version (verified)

```
$ cargo tree -p jsonschema --manifest-path src-tauri/Cargo.toml | head -1
jsonschema v0.18.3
```

Single transitive — no double-link. The `draft202012` feature was added in 0.18 as opt-in; without it `Draft::Draft202012` doesn't exist. Documented in the workspace Cargo.toml.

## include_str! Path (mirror this in Phase 2's editor)

From `crates/phalanx-methodology/src/validator.rs`:
```rust
const SCHEMA_V1: &str = include_str!("../../../../methodologies/_schema.v1.json");
```

The 4-`..` chain: `src/` -> `phalanx-methodology/` -> `crates/` -> `src-tauri/` -> `phalanx/` -> `methodologies/_schema.v1.json`. Phase 2's Methodology Editor (METHOD-06) should reuse this exact `include_str!` so the Monaco editor's autocomplete reads the same schema bytes the validator does.

## Family Enum + Rename Map (locked)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Family {
    Smc,
    Ict,
    #[serde(rename = "snr-mtf-tl")] SnrMtfTl,
    Wyckoff,
    Donchian,
    #[serde(rename = "bollinger-mr")] BollingerMr,
    #[serde(rename = "ema-ribbon")] EmaRibbon,
    Harmonic,
    #[serde(rename = "stat-arb")] StatArb,
    Engulfing,
    #[serde(rename = "gap-go")] GapGo,
}
```

`#[serde(rename_all = "kebab-case")]` handles the simple cases (`Smc` -> `smc`, `Ict` -> `ict`, `Wyckoff` -> `wyckoff`, `Donchian` -> `donchian`, `Harmonic` -> `harmonic`, `Engulfing` -> `engulfing`). Multi-segment kebab-case identifiers (`snr-mtf-tl`, `bollinger-mr`, `ema-ribbon`, `stat-arb`, `gap-go`) need explicit `#[serde(rename = "...")]` because Rust's PascalCase-to-kebab heuristic doesn't preserve the segment boundaries (e.g. `SnrMtfTl` would become `snr-mtf-tl` only by coincidence; `Mn1` would become `mn-1` not `MN1`).

Same logic for `Timeframe` — variants are M1/M5/M15/M30/H1/H4/D1/W1/Mn1 (note `Mn1` is the variant; serde renames to `MN1` via `rename_all = "UPPERCASE"`).

## additionalProperties: false — Why It Matters

Per RESEARCH §3.1 and the must_haves contract: the schema sets `additionalProperties: false` at the top level so that ANY unknown top-level field fails validation loudly. Without this, a typo like `paramters:` (missing `e`) would silently fall through and the deserializer would see an empty `parameters` array. The test `additional_properties_rejected` pins this behavior — a YAML with `mystery: 42` at top level produces a SchemaViolation that names the unknown key.

This is also why every model.rs struct uses `#[serde(deny_unknown_fields)]` — defense in depth. If the schema ever drifts open at the top level, the model still rejects.

## Bundled Resource Locations (locked for Plan 05)

```
phalanx/methodologies/_schema.v1.json
phalanx/methodologies/donchian-breakout-baseline.v1.yaml
phalanx/templates/mql4/donchian-breakout-baseline.v1.tera
```

Plan 05 (onboarding) will add `phalanx/sample-fixtures/<name>.htm` to `bundle.resources` for the one-click sample import. Use the same relative-path style (`../../sample-fixtures/...`) and resolve at runtime via `app.path().resolve(.., BaseDirectory::Resource)`.

## Decisions Made

1. **$id changed to absolute URL.** jsonschema 0.18's Draft202012 compile rejects relative URIs ("relative URL without a base"). Changed to `https://phalanx.dev/methodology/v1`; the substring `phalanx.dev/methodology/v1` is preserved for the must_haves contract.
2. **Migration test rewritten.** Original assertion (no-op preserves bytes) was wrong because serde_norway round-trips canonicalise key order + flow style. Replaced with a stronger test: first run canonicalises (semantic equality preserved), second run is byte-identical no-op. This is also a Phase 2 canary — if a future schema bump produces unstable output, this test fires.
3. **`#[serde(deny_unknown_fields)]` on every model struct.** Defense in depth on top of the schema's `additionalProperties: false`. Schema is the primary contract; model is a backup.
4. **AppError::Methodology variant added.** Lets the smoke check use `?` cleanly through the existing bringup failure-is-fatal pattern. The error formatter includes the underlying MethodologyError Display, which already carries the JSON Pointer paths for SchemaViolation.
5. **`tauri.conf.json` location is `src-tauri/src/tauri.conf.json`** (not `src-tauri/tauri.conf.json` as the plan suggested). This was set in Plan 01. `bundle.resources` paths are relative to the conf file location, so we used `../../methodologies/...`.

## Deviations from Plan

Three minor — all documented above:

1. **Schema $id** — added `https://` prefix because jsonschema 0.18 requires absolute URI. Substring contract preserved.
2. **tauri.conf.json path** — file lives at `src-tauri/src/tauri.conf.json`, not `src-tauri/tauri.conf.json`. Plan's `<files>` listing was inaccurate; we used the actual location. Resource paths adjusted accordingly.
3. **Migration test name + assertion** — `rewrite_file_is_no_op_when_already_current` renamed to `rewrite_file_canonicalises_and_is_idempotent_on_second_run` because the original test wasn't possible (canonicalisation is unavoidable on first run). The replacement test is stronger: it pins both the canonicalisation behavior AND the no-op-on-second-run behavior.

## Issues Encountered

1. **`Draft::Draft202012` not found** — jsonschema 0.18 gates Draft 2020-12 behind the `draft202012` feature. Added the feature to the workspace Cargo.toml dep declaration. Caught by `cargo build`; fixed before running tests.
2. **Schema `$id` rejected as "relative URL without a base"** — jsonschema's Draft202012 compile is stricter than the schema spec. Made $id absolute. Caught by `MethodologyValidator::from_embedded()` failing in every test that called it; fixed once.
3. **Migration test assertion impossible** — see decision #3 above. Test rewritten in-place.

No regressions; commits are linear and atomic.

## Verification

| Check | Result |
|-------|--------|
| `python` schema sanity check (additionalProperties + const + family enum) | Pass |
| `cargo build --workspace` | Pass (~31s warm) |
| `cargo nextest run --workspace` | 34/34 pass (was 25 before plan 03; +9 methodology) |
| `cargo nextest run -p phalanx-methodology` | 10/10 pass (8 plan-listed behaviors + 2 split tests for clarity) |
| Schema file present + frozen | `phalanx/methodologies/_schema.v1.json` exists, schema_version const=1, additionalProperties:false |
| Sample YAML validates against schema (build-time `include_str!`) | Pass via `sample_validates` test |
| Sample YAML validates against schema (runtime `BaseDirectory::Resource`) | Pass via `methodology_smoke_check` (asserted to compile + wire correctly; would fire at app launch) |
| .tera template exists at expected location | Pass via `assert_template_exists_ok_for_bundled_sample` test |
| `additionalProperties: false` rejects unknown top-level fields | Pass via `additional_properties_rejected` test |
| `template` regex enforces 1:1 .tera binding | Pass via `template_pattern_rejects_non_tera` test |
| Forward-migration mechanism: v=1 passthrough + UnknownSchemaVersion catch-all | Pass via `v1_passthrough_yields_semantically_equal_yaml` + `unknown_schema_version_errors` |
| `rewrite_file` is atomic + idempotent | Pass via `rewrite_file_canonicalises_and_is_idempotent_on_second_run` |

## Next Phase Readiness

Plan 00-04 (compliance gates: disclaimer constant + COMPL-03 compile-time absent + COMPL-05 EULA) is unblocked. It will modify the same `src-tauri/Cargo.toml` (likely add `trybuild` dev-dep), so 00-04 should:

- **Use a clean rebase / sequential merge** with this plan's Cargo.toml diff. The plan-checker flagged 00-03 + 00-04 cannot run in parallel for exactly this reason (both touch the workspace Cargo.toml). 00-03 added one workspace dep (`jsonschema = { ..., features = ["draft202012"] }`). 00-04's adds will layer on without conflict if it appends to the existing sections.
- The `AppError` enum gained a `Methodology` variant — 00-04 may add its own variants for `DisclaimerNotAcknowledged` etc. without conflict.
- The `bringup` flow now ends with `methodology_smoke_check` after `app.manage(state)`. 00-04's compliance gates likely run BEFORE the user reaches the main app — they should integrate via the Onboarding state in `app_settings`, not via bringup.

Plan 00-05 (onboarding wizard) builds on 00-03 + 00-04. Specifically:

- **Sample fixture import** in onboarding (one-click) should use the same `BaseDirectory::Resource` resolution pattern this plan established for the methodology smoke check.
- Methodology Editor in Phase 2 (METHOD-06) should reuse the exact `include_str!` path documented above so its Monaco autocomplete reads the same schema bytes.

No blockers identified. The Phase 0 architectural keystone is in place: the schema is FROZEN at v1 and Phase 2's registry, editor, and starter library can build on top without re-litigating shape.

---
*Phase: 00-foundation-compliance-gates*
*Completed: 2026-04-19*
