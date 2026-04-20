---
phase: 03-mql4-ea-generator
plan: 03
subsystem: database
tags: [rust, sqlite, sqlx, magic-numbers, allocator, race-safe, pre-scan, regex, security]

# Dependency graph
requires:
  - phase: 03-01
    provides: Wave-2 placeholder stubs (magic_numbers.rs, ea_files.rs), RepositoryError base variants, AppError::MagicExhausted pre-declared

provides:
  - MagicAllocator struct with claim/revoke/reserve_external/check_exhaustion_canary
  - ea_files repository module (insert_ea_file, get_ea_file, list_ea_files_for_trader, soft_delete_ea_file, EaFileRow)
  - Forward-only migration 20260420040000_generator.sql (magic_numbers + ea_files tables, schema_version 5)
  - services/magic_pre_scan::pre_scan_external_magics (hardened: 2 MiB limit, 500ms timeout, symlink refusal, malformed-tolerant)
  - RepositoryError: MagicNamespaceExhausted, MagicAllocationConflict, MagicNotFound
  - Exhaustive RepositoryError match coverage in error.rs, lib.rs, onboarding.rs, sample_fixture.rs

affects: [03-04-generate-command, 05-forward-test]

# Tech tracking
tech-stack:
  added:
    - regex = "1" promoted to workspace dependency (phalanx-app + phalanx-mql4-lint now use workspace = true)
  patterns:
    - Race-safe INSERT without OR ABORT: plain INSERT + retry on SQLite error codes 1555/2067 (belt-and-suspenders for PK vs UNIQUE)
    - Soft-delete + never-reclaim: revoked_at column, MAX(magic)+1 allocator skips all rows (including revoked)
    - Partial UNIQUE index (WHERE deleted_at IS NULL) — SQLite table-level UNIQUE with NULL columns does NOT enforce uniqueness; partial index is the correct solution
    - OnceLock compiled-regex for pre-scan (compile-once pattern, matches phalanx-mql4-lint discipline)
    - RawTuple -> TryFrom<RawRow> for datetime-TEXT columns (consistent with backtest_runs.rs self-contained module discipline)

key-files:
  created:
    - phalanx/src-tauri/migrations/20260420040000_generator.sql
    - phalanx/src-tauri/crates/phalanx-repository/src/magic_numbers.rs
    - phalanx/src-tauri/crates/phalanx-repository/src/ea_files.rs
    - phalanx/src-tauri/crates/phalanx-repository/tests/magic_numbers.rs
    - phalanx/src-tauri/crates/phalanx-repository/tests/ea_files.rs
    - phalanx/src-tauri/src/services/magic_pre_scan.rs
    - phalanx/src-tauri/src/tests/magic_pre_scan.rs
  modified:
    - phalanx/src-tauri/crates/phalanx-repository/src/lib.rs (3 new RepositoryError variants + Phase 03 re-exports)
    - phalanx/src-tauri/src/services/mod.rs (pub mod magic_pre_scan)
    - phalanx/src-tauri/src/lib.rs (exhaustive RepositoryError match in bringup)
    - phalanx/src-tauri/src/error.rs (From<RepositoryError> exhaustive match)
    - phalanx/src-tauri/src/commands/onboarding.rs (map_repo_error exhaustive match)
    - phalanx/src-tauri/src/services/sample_fixture.rs (exhaustive match)
    - phalanx/src-tauri/Cargo.toml (regex = "1" workspace dep)
    - phalanx/src-tauri/src/Cargo.toml (regex.workspace = true, uuid.workspace = true)
    - phalanx/src-tauri/crates/phalanx-mql4-lint/Cargo.toml (regex = "1" → regex.workspace = true)

key-decisions:
  - "SQLite PK violation on magic_numbers fires error code 1555 (SQLITE_CONSTRAINT_PRIMARYKEY), not 2067 (SQLITE_CONSTRAINT_UNIQUE) — RESEARCH §Section 5 MEDIUM confidence resolved: allocator accepts BOTH codes (belt-and-suspenders) since which fires depends on SQLite version"
  - "Partial UNIQUE index (WHERE deleted_at IS NULL) instead of table UNIQUE(write_path, deleted_at) — SQLite NULL != NULL in UNIQUE constraints means two active rows with same path would NOT conflict under table constraint; partial index is the only correct solution"
  - "schema_versions version number is 5 for this migration — version 4 was already claimed by 20260420030001_tournament.sql (Plan 02-03). Version numbering is sequential across all plans, not per-crate"
  - "RawTuple TryFrom pattern for EaFileRow (matching backtest_runs.rs) instead of sqlx::FromRow + TryFrom<String> for NaiveDateTime — orphan rule prevents implementing foreign trait for foreign type; self-contained tuple approach is the established pattern"
  - "regex promoted to workspace dep — phalanx-mql4-lint was using regex = '1' directly; magic_pre_scan needs the same crate; workspace alignment avoids two regex instantiations"

patterns-established:
  - "Race-safe INSERT retry: plain INSERT (no OR ABORT/IGNORE) + match on SQLite error codes 1555/2067 + MAX_CLAIM_RETRIES=10; concurrent claimer scenario proven by 10-concurrent-task test"
  - "Never-reclaim soft-delete: MAX(magic)+1 strategy is correct because we never reclaim — revoked rows remain in table, MAX() always advances past them, gap-finding is unnecessary"
  - "Partial UNIQUE index for soft-delete active-uniqueness: CREATE UNIQUE INDEX ... WHERE deleted_at IS NULL is the canonical SQLite pattern when NULL-uniqueness is needed"
  - "Hardened IO service pattern: OnceLock regex + tokio::time::timeout wrapper + metadata-first symlink check + byte-limit before read + UTF-8 validation after read — all 5 guards present and proven by tests"
  - "Exhaustion canary: warn at 90% via COUNT(*) check before INSERT — surfaces leak before failure occurs, actionable for ops"

requirements-completed: [GEN-05]

# Metrics
duration: 35min
completed: 2026-04-20
---

# Phase 3 Plan 03: Magic-Number Allocator + EA File Audit + Hardened Pre-Scan Summary

**SQLite-backed `MagicAllocator` (namespace 8M-8.9M, race-safe INSERT+retry, soft-delete never-reclaim), `ea_files` audit table, and security-hardened MT4/Experts/ pre-scan (2 MiB limit, 500ms timeout, symlink refusal, malformed-tolerant) — proven by 21 new tests including 10-concurrent-claim race test**

## Performance

- **Duration:** 35 min
- **Started:** 2026-04-20T08:00:00Z
- **Completed:** 2026-04-20T08:35:00Z
- **Tasks:** 3
- **Files modified:** 16 (7 created + 9 modified)

## Accomplishments

- Forward-only migration `20260420040000_generator.sql` adds `magic_numbers` + `ea_files` with correct constraints (CHECK bounds, FK, partial UNIQUE index for active-path uniqueness)
- `MagicAllocator` delivers race-safe allocation proven by 10-concurrent-task tokio test — all 10 claims succeed with distinct numbers; RESEARCH §Section 5 MEDIUM confidence on error code resolved: code `1555` fires (SQLITE_CONSTRAINT_PRIMARYKEY), allocator accepts both 1555 + 2067
- `ea_files` module mirrors `backtest_runs.rs` discipline — RawTuple TryFrom, self-contained datetime helper, borrowed input struct
- `pre_scan_external_magics` passes all 8 security hardening tests: oversized skip, malformed UTF-8 skip, symlink refusal, empty/non-.mq4 dir tolerance, out-of-namespace drop, constant verification

## Task Commits

Each task was committed atomically:

1. **Task 1: Migration + MagicAllocator + race-safe claim** - `1868f81` (feat — TDD: 9 tests)
2. **Task 2: ea_files repository module** - `37e4752` (feat — TDD: 4 tests)
3. **Task 3: Hardened pre-scan + RepositoryError match coverage** - `c7b3183` (feat — TDD: 8 tests)

## Files Created/Modified

- `phalanx/src-tauri/migrations/20260420040000_generator.sql` — magic_numbers + ea_files tables, schema version 5, partial UNIQUE index
- `phalanx/src-tauri/crates/phalanx-repository/src/magic_numbers.rs` — MagicAllocator with claim/revoke/reserve_external/check_exhaustion_canary
- `phalanx/src-tauri/crates/phalanx-repository/src/ea_files.rs` — EaFileRow, EaFileInput, CRUD functions
- `phalanx/src-tauri/crates/phalanx-repository/src/lib.rs` — 3 new RepositoryError variants + Phase 03 re-exports
- `phalanx/src-tauri/crates/phalanx-repository/tests/magic_numbers.rs` — 9 tests (fresh claim, skip-reserved, 10-concurrent, exhaustion, revoke+no-reuse, canary const, SQLite code, idempotent reserve, revoke-nonexistent)
- `phalanx/src-tauri/crates/phalanx-repository/tests/ea_files.rs` — 4 tests (round-trip, FK violation, partial UNIQUE, list with include_deleted)
- `phalanx/src-tauri/src/services/magic_pre_scan.rs` — Hardened pre-scan service (all 5 Security-Engineer guards)
- `phalanx/src-tauri/src/tests/magic_pre_scan.rs` — 8 integration tests at host-crate test boundary
- `phalanx/src-tauri/src/services/mod.rs` — pub mod magic_pre_scan
- `phalanx/src-tauri/src/lib.rs` — exhaustive bringup RepositoryError match
- `phalanx/src-tauri/src/error.rs` — From<RepositoryError> exhaustive match
- `phalanx/src-tauri/src/commands/onboarding.rs` — map_repo_error exhaustive match
- `phalanx/src-tauri/src/services/sample_fixture.rs` — exhaustive match
- `phalanx/src-tauri/Cargo.toml` — regex = "1" workspace dep
- `phalanx/src-tauri/src/Cargo.toml` — regex.workspace, uuid.workspace
- `phalanx/src-tauri/crates/phalanx-mql4-lint/Cargo.toml` — regex = "1" → regex.workspace

## Decisions Made

**SQLite error code resolution (RESEARCH §5 MEDIUM confidence resolved):** Running the actual test confirms code `1555` (SQLITE_CONSTRAINT_PRIMARYKEY) fires for PK violations — not `2067` (SQLITE_CONSTRAINT_UNIQUE). The allocator accepts both to handle future SQLite version differences. This is the definitive reference for future repository code.

**Partial UNIQUE index over table UNIQUE:** `UNIQUE(write_path, deleted_at)` at the table level does NOT enforce active-row uniqueness because SQLite treats NULL != NULL in UNIQUE constraints. `CREATE UNIQUE INDEX ... WHERE deleted_at IS NULL` correctly prevents two active rows pointing at the same write path.

**schema_versions version 5:** Version 4 was already claimed by Plan 02-03's tournament migration. The schema_versions table enforces uniqueness, causing all existing tests to fail on migration apply. Corrected to version 5 — sequential across all plans.

**MAX(magic)+1 strategy (not gap-finding):** Since we never reclaim, MAX()+1 always advances forward. Gap-finding would be O(N) and unnecessary complexity. The strategy is correct and provably simple.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] UNIQUE(write_path, deleted_at) table constraint fails to enforce active-row uniqueness**
- **Found during:** Task 2 (test `unique_write_path_prevents_duplicate_undeleted_rows` failed)
- **Issue:** SQLite treats NULL != NULL in UNIQUE constraints. Two rows with `deleted_at=NULL` sharing the same `write_path` do NOT violate `UNIQUE(write_path, deleted_at)`.
- **Fix:** Replaced table-level UNIQUE with `CREATE UNIQUE INDEX ix_ea_files_active_path ON ea_files(write_path) WHERE deleted_at IS NULL` — partial index correctly enforces the invariant.
- **Files modified:** `phalanx/src-tauri/migrations/20260420040000_generator.sql`
- **Verification:** Test passes; 44/44 repository tests pass.
- **Committed in:** `1868f81` (Task 1 commit — migration was already staged)

**2. [Rule 3 - Blocking] schema_versions.version=4 conflicts with tournament migration**
- **Found during:** Task 1 (all 44 existing repository tests failed with UNIQUE constraint on schema_versions)
- **Issue:** Migration `20260420030001_tournament.sql` already inserts `version=4`. New migration also inserted `version=4`.
- **Fix:** Changed to `INSERT INTO schema_versions (version) VALUES (5)`.
- **Files modified:** `phalanx/src-tauri/migrations/20260420040000_generator.sql`
- **Verification:** All 44 tests pass after fix.
- **Committed in:** `1868f81`

**3. [Rule 3 - Blocking] TryFrom<String> for NaiveDateTime orphan rule violation**
- **Found during:** Task 2 (ea_files.rs compilation)
- **Issue:** `impl TryFrom<String> for NaiveDateTime` violates orphan rules (both types are foreign). Plan's proposed `#[sqlx(try_from = "String")]` approach requires this impl.
- **Fix:** Used `RawEaRow` tuple type + `TryFrom<RawEaRow> for EaFileRow` — the established pattern from `backtest_runs.rs`. Self-contained `parse_naive_datetime` helper duplicated per Plan 01-02 module discipline.
- **Files modified:** `phalanx/src-tauri/crates/phalanx-repository/src/ea_files.rs`
- **Verification:** Compiles; 4 ea_files tests pass.
- **Committed in:** `37e4752`

**4. [Rule 3 - Blocking] RepositoryError match non-exhaustive in 4 host-crate match sites**
- **Found during:** Task 3 (host crate compilation)
- **Issue:** Adding 3 new `RepositoryError` variants broke exhaustive match in `error.rs` (From impl), `lib.rs` (bringup), `commands/onboarding.rs` (map_repo_error), `services/sample_fixture.rs` — all fail to compile.
- **Fix:** Added the 3 new variant arms to all 4 match sites. `MagicNamespaceExhausted → AppError::MagicExhausted` (pre-declared by Plan 03-01). Plan 03-04 retains ownership of the full host-layer mapping; this fix just makes the match exhaustive.
- **Files modified:** 4 files listed above
- **Verification:** `cargo check -p phalanx-app` clean; 310/310 workspace tests pass.
- **Committed in:** `c7b3183`

**5. [Rule 1 - Bug] Clippy: `std::io::Error::new(ErrorKind::Other, ...)` → `std::io::Error::other(...)`**
- **Found during:** Task 3 (clippy --workspace -D warnings)
- **Issue:** Newer Rust API `std::io::Error::other()` is cleaner; clippy flags the old form.
- **Fix:** One-line change in `magic_pre_scan.rs`.
- **Files modified:** `phalanx/src-tauri/src/services/magic_pre_scan.rs`
- **Verification:** `cargo clippy --workspace --all-targets -- -D warnings` clean.
- **Committed in:** `c7b3183`

---

**Total deviations:** 5 auto-fixed (2 Rule 1 bugs, 3 Rule 3 blocking issues)
**Impact on plan:** All fixes were load-bearing. The UNIQUE index fix is a correctness improvement over the plan's specified constraint. No scope creep.

## Issues Encountered

Plan 03-02 (running in parallel) had added `insta = { workspace = true }` to phalanx-mql4-gen but the workspace Cargo.toml already had `insta` defined — no action needed. `regex` was not in the workspace; promoted as part of Task 3.

## Next Phase Readiness

- **Plan 03-04 (generate command + AppState wiring) READY:** `MagicAllocator::claim/revoke/reserve_external` available via `phalanx_repository::MagicAllocator`. `AppError::MagicExhausted` pre-declared. `services::magic_pre_scan::pre_scan_external_magics` wired for Settings/first-run invocation.
- **SQLite error code canonical reference:** `1555` fires for PK violations in this environment. Both 1555+2067 accepted in allocator for future-proofing.
- **No blockers:** 310/310 workspace tests pass; clippy + build clean.

## Verification Results

1. `cargo nextest run -p phalanx-repository` — 44 tests pass (magic_numbers: 9, ea_files: 4, migration: 4, existing: 27)
2. `cargo nextest run --test magic_pre_scan` — 8 tests pass (all hardening guards verified)
3. `cargo nextest run --workspace` — 310/310 pass, 2 skipped (Playwright e2e)
4. `cargo clippy --workspace --all-targets -- -D warnings` — clean
5. `cargo build --workspace` — clean
6. Race safety: 10-concurrent `claim()` futures all return distinct magic numbers
7. Never-reuse: revoke + next claim returns next value after revoked, not same
8. Hardening constants: MAX_FILE_BYTES=2MiB, PER_FILE_TIMEOUT_MS=500 confirmed by test assertions

---
*Phase: 03-mql4-ea-generator*
*Completed: 2026-04-20*
