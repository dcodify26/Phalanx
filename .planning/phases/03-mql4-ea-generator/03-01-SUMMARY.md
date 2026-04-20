---
phase: 03-mql4-ea-generator
plan: 01
subsystem: mql4-lint
tags: [rust, mql4, regex, look-ahead-lint, json-schema, ci, wave-coordination]

# Dependency graph
requires:
  - phase: 02-methodology-tournament-scoring
    provides: methodology registry, ParameterKind enum, placeholder .tera files, Wave-2 pre-declared placeholder pattern
  - phase: 00-foundation-compliance-gates
    provides: schema frozen at v1 (METHOD-00), workspace structure, CI workflow scaffold

provides:
  - shift_literal ParameterKind variant (schema add-only extension, v1 stays frozen)
  - phalanx-mql4-lint pure crate (4 rules: banned_tokens, shift_guard, ibarshift_zero, ordersend_sl)
  - LintFinding struct (Rust-diagnostic output shape, CI-ready)
  - phalanx-mql4-lint CLI binary (scans .tera, exits 1 on violations)
  - CI lint step in phalanx/.github/workflows/ci.yml
  - Wave 2+3 placeholder files (services/generate.rs, commands/generate.rs, magic_numbers.rs, ea_files.rs)
  - AppError::Generator, Lint, MagicExhausted pre-declared variants

affects: [03-02-mql4-generator-engine, 03-03-magic-allocator, 03-04-generate-command, 03-05-generate-ui]

# Tech tracking
tech-stack:
  added:
    - regex = "1" (phalanx-mql4-lint dep — pattern matching for MQL4 token rules)
    - tempfile = "3" (phalanx-mql4-lint dev-dep — CLI exit-code test fixtures)
  patterns:
    - Wave-2 pre-declared placeholder pattern extended from Phase 2 to Phase 3
    - Pure-crate discipline for lint: no I/O, no async, no Tauri — service layer owns I/O
    - Rust-diagnostic output shape for lint findings (file:line:col: [rule_id] message + help)
    - OnceLock compiled-regex pattern (compile-once, use-many for lint rules)

key-files:
  created:
    - phalanx/src-tauri/crates/phalanx-mql4-lint/Cargo.toml
    - phalanx/src-tauri/crates/phalanx-mql4-lint/src/lib.rs
    - phalanx/src-tauri/crates/phalanx-mql4-lint/src/finding.rs
    - phalanx/src-tauri/crates/phalanx-mql4-lint/src/rules/mod.rs
    - phalanx/src-tauri/crates/phalanx-mql4-lint/src/rules/banned_tokens.rs
    - phalanx/src-tauri/crates/phalanx-mql4-lint/src/rules/shift_guard.rs
    - phalanx/src-tauri/crates/phalanx-mql4-lint/src/rules/ibarshift_zero.rs
    - phalanx/src-tauri/crates/phalanx-mql4-lint/src/rules/ordersend_sl.rs
    - phalanx/src-tauri/crates/phalanx-mql4-lint/src/bin/lint.rs
    - phalanx/src-tauri/crates/phalanx-mql4-lint/tests/rules.rs
    - phalanx/src-tauri/src/services/generate.rs (placeholder)
    - phalanx/src-tauri/src/commands/generate.rs (placeholder)
    - phalanx/src-tauri/crates/phalanx-repository/src/magic_numbers.rs (placeholder)
    - phalanx/src-tauri/crates/phalanx-repository/src/ea_files.rs (placeholder)
  modified:
    - phalanx/methodologies/_schema.v1.json (shift_literal enum + allOf if/then conditional)
    - phalanx/src-tauri/crates/phalanx-methodology/src/model.rs (ParameterKind::ShiftLiteral)
    - phalanx/src-tauri/crates/phalanx-methodology/tests/schema_validation.rs (+3 shift_literal tests)
    - phalanx/src-tauri/Cargo.toml (workspace members += phalanx-mql4-lint, alphabetical order)
    - phalanx/src-tauri/crates/phalanx-mql4-gen/src/lib.rs (lint-lives-in-lint-crate comment)
    - phalanx/src-tauri/src/services/mod.rs (pub mod generate under Phase 03 marker)
    - phalanx/src-tauri/src/commands/mod.rs (pub mod generate + allow(unused_imports) glob)
    - phalanx/src-tauri/src/error.rs (AppError::Generator, Lint, MagicExhausted)
    - phalanx/src-tauri/crates/phalanx-repository/src/lib.rs (pub mod magic_numbers, ea_files)
    - phalanx/.github/workflows/ci.yml (replaced Plan 00-01 stub step with real lint step)

key-decisions:
  - "shift_literal schema extension is v1 ADD-ONLY (schema_version stays at 1; FROZEN contract from Plan 00-03 preserved — no breaking change, existing methodologies keep validating)"
  - "Plan 00-01 stub binary at phalanx-mql4-gen/src/bin/lint.rs deleted; lint lives in dedicated phalanx-mql4-lint crate only (single binary workspace-wide)"
  - "ordersend_sl test fixtures use entry_price variable (not raw Ask/Bid) to isolate the ordersend_sl rule from banned_tokens cross-firing"
  - "ParameterKind serde rename changed from lowercase to snake_case — existing variants (Int, Float, Bool, Enum) serialise identically; ShiftLiteral needs snake_case for shift_literal"

patterns-established:
  - "Wave-2/3 pre-declared placeholder pattern: single-line doc-comment stubs with Phase 03 section comment markers; downstream plans OVERWRITE via full Write (never Edit)"
  - "Pure lint crate: no I/O, no external side-effects — all file walking lives in the CLI binary and test harness, not in the lint functions themselves"
  - "Compiled-regex OnceLock per rule module: compile regex once at first call, reuse for all subsequent invocations"

requirements-completed: [GEN-02, GEN-03, GEN-12]

# Metrics
duration: 12min
completed: 2026-04-20
---

# Phase 3 Plan 01: MQL4-Lint Wave 1 Foundation Summary

**Dedicated `phalanx-mql4-lint` pure crate with 4 look-ahead rules (regex-based), Rust-diagnostic LintFinding output, CI binary blocking PRs, and `shift_literal` schema extension enforcing integer-only shift parameters at methodology validation time**

## Performance

- **Duration:** 12 min
- **Started:** 2026-04-20T07:27:00Z
- **Completed:** 2026-04-20T07:39:00Z
- **Tasks:** 3
- **Files modified:** 24 (10 created + 14 modified/deleted)

## Accomplishments

- `shift_literal` added to `_schema.v1.json` as a v1 add-only extension (allOf/if/then enforces integer-only + min >= 1); schema_version stays at 1 — Phase 0 FROZEN contract preserved
- `phalanx-mql4-lint` pure crate ships with 4 rules, CLI binary, 12 tests, and `all_bundled_templates_clean` integration test; CLI exits 0 against 8 placeholder templates
- Wave 2+3 placeholder files pre-declared (services/generate.rs, commands/generate.rs, magic_numbers.rs, ea_files.rs, AppError::Generator/Lint/MagicExhausted)

## Task Commits

Each task was committed atomically:

1. **Task 1: shift_literal schema + ParameterKind enum** - `4438d51` (feat — TDD: 30 tests, was 27)
2. **Task 2: phalanx-mql4-lint crate + CI wiring** - `07e9f81` (feat — TDD: 12 rule tests + CLI exit-code)
3. **Task 3: Wave 2+3 placeholder files + AppError variants** - `1b404a7` (feat — 277 workspace tests pass)

## Files Created/Modified

- `phalanx/methodologies/_schema.v1.json` — Added `shift_literal` enum value + allOf conditional (integer + min >= 1)
- `phalanx/src-tauri/crates/phalanx-methodology/src/model.rs` — `ParameterKind::ShiftLiteral`, serde renamed to `snake_case`
- `phalanx/src-tauri/crates/phalanx-methodology/tests/schema_validation.rs` — 3 new shift_literal tests
- `phalanx/src-tauri/crates/phalanx-mql4-lint/` — Full new crate (Cargo.toml, lib.rs, finding.rs, 4 rule modules, CLI binary, test file)
- `phalanx/src-tauri/Cargo.toml` — workspace members += phalanx-mql4-lint (alphabetical)
- `phalanx/src-tauri/crates/phalanx-mql4-gen/src/lib.rs` — Comment noting lint lives in lint crate
- `phalanx/.github/workflows/ci.yml` — Replaced Phase 0 stub step with real `phalanx-mql4-lint` CI step (GEN-12)
- `phalanx/src-tauri/src/services/generate.rs` — Placeholder stub for Plan 03-04
- `phalanx/src-tauri/src/commands/generate.rs` — Placeholder stub for Plan 03-04
- `phalanx/src-tauri/src/services/mod.rs` — pub mod generate + Phase 03 section comment
- `phalanx/src-tauri/src/commands/mod.rs` — pub mod generate + allow(unused_imports) glob
- `phalanx/src-tauri/src/error.rs` — AppError::Generator, Lint, MagicExhausted pre-declared
- `phalanx/src-tauri/crates/phalanx-repository/src/magic_numbers.rs` — Placeholder for Plan 03-03
- `phalanx/src-tauri/crates/phalanx-repository/src/ea_files.rs` — Placeholder for Plan 03-03
- `phalanx/src-tauri/crates/phalanx-repository/src/lib.rs` — pub mod magic_numbers, ea_files

## Decisions Made

**shift_literal schema extension is v1 ADD-ONLY:** The `shift_literal` enum value is added to the existing Parameter.kind list without incrementing schema_version. The allOf/if/then JSON Schema conditional enforces integer-only + min >= 1 only when `kind == shift_literal`, so existing methodologies with `kind: int/float/bool/enum` are completely unaffected. This is the Phase 0 FROZEN contract preservation audit trail: schema_version = 1 throughout the v1 lifecycle.

**Plan 00-01 stub deleted:** The Phase 0 stub at `phalanx-mql4-gen/src/bin/lint.rs` is removed. The real lint binary in `phalanx-mql4-lint` replaces it entirely. Having two binaries named `lint` would cause cargo confusion. Only `phalanx-mql4-lint/src/bin/lint.rs` exists workspace-wide.

**ParameterKind serde rename_all changed from lowercase to snake_case:** Needed for `ShiftLiteral` to serialise as `shift_literal`. Existing variants (Int, Float, Bool, Enum) map identically under both conventions (all single-word), so this is a non-breaking change.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] ordersend_sl test fixtures used raw Ask/Bid tokens**
- **Found during:** Task 2 (GREEN phase — tests ran against implemented rules)
- **Issue:** The plan-specified fixture `OrderSend(Symbol(), OP_BUY, 0.1, Ask, 3, sl_price, ...)` triggers the `banned_tokens` rule because `Ask` is a banned look-ahead token, producing 2 findings instead of 0/1.
- **Fix:** Replaced `Ask` with `entry_price` variable in both positive and negative OrderSend test fixtures to isolate the `ordersend_sl` rule from cross-firing with `banned_tokens`.
- **Files modified:** `phalanx-mql4-lint/tests/rules.rs`
- **Verification:** Both ordersend tests pass with exactly the expected finding count.
- **Committed in:** `07e9f81` (Task 2 commit)

**2. [Rule 1 - Bug] Clippy needless_range_loop in ordersend_sl.rs**
- **Found during:** Task 2 (clippy --workspace --all-targets -- -D warnings)
- **Issue:** `for i in open_pos..bytes.len()` triggers `clippy::needless_range_loop` because `bytes[i]` could use an iterator.
- **Fix:** Changed to `for (i, &byte) in bytes.iter().enumerate().skip(open_pos)`.
- **Files modified:** `phalanx-mql4-lint/src/rules/ordersend_sl.rs`
- **Verification:** clippy clean.
- **Committed in:** `07e9f81` (Task 2 commit)

---

**Total deviations:** 2 auto-fixed (both Rule 1 — bugs found during implementation)
**Impact on plan:** Both fixes necessary for correctness. No scope creep. The test fixture fix preserves the plan's stated intent (isolate each rule); the clippy fix maintains the workspace's `-D warnings` discipline.

## Issues Encountered

None beyond the two auto-fixed deviations above.

## Next Phase Readiness

- **Wave 2 (03-02, 03-03) READY:** `phalanx-mql4-lint` crate importable as a dependency; `shift_literal` kind accepted by schema validator; all Wave 2+3 placeholder stubs pre-declared with Phase 03 markers
- **Wave 3 (03-04) READY:** `services/generate.rs`, `commands/generate.rs`, `AppError::Generator/Lint/MagicExhausted` pre-declared; no merge conflicts possible on parallel Wave 2 execution
- **CI enforcing from now:** Every PR runs `phalanx-mql4-lint` binary against `phalanx/templates/mql4/`; non-zero findings block merge (GEN-12 live)
- **No blockers:** All 277 workspace tests pass; clippy + build clean

## Verification Results

1. `cargo nextest run -p phalanx-methodology` — 30 tests pass (was 27; +3 shift_literal tests)
2. `cargo nextest run -p phalanx-mql4-lint` — 12 tests pass (rule pairs + CLI exit-code + bundled templates clean)
3. `cargo run -p phalanx-mql4-lint --release -- ../templates/mql4` — exit 0, "scanned 8 template(s), no findings"
4. `find ... -name 'lint.rs' -path '*/bin/*'` — only `phalanx-mql4-lint/src/bin/lint.rs` (stub deleted)
5. All 6 Wave 2+3 placeholder files exist with single-line doc comments
6. `cargo build --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` — both clean
7. `.github/workflows/ci.yml` contains `phalanx-mql4-lint` invocation (GEN-12 satisfied)
8. `cargo nextest run --workspace` — 277 tests pass, 2 skipped (Playwright e2e)

---
*Phase: 03-mql4-ea-generator*
*Completed: 2026-04-20*
