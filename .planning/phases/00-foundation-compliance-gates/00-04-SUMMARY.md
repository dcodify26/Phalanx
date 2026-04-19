---
phase: 00-foundation-compliance-gates
plan: 04
subsystem: compliance
tags: [compliance, compl-01, compl-03, compl-05, disclaimer, account-kind, trybuild, audit-script, eula, demo-only, compile-time-invariant]

# Dependency graph
requires:
  - phase: 00-foundation-compliance-gates/00-01
    provides: Cargo workspace + 7 leaf crates (need phalanx-domain to add disclaimer + account modules) + .github/workflows/ci.yml (we extend it)
  - phase: 00-foundation-compliance-gates/00-02
    provides: AppState + app_settings table with disclaimer_acknowledged_at + disclaimer_version columns + compliance_log table (Plan 05 modal will write here on ack)
provides:
  - phalanx_domain::DISCLAIMER_VERSION (i32 = 1) + DISCLAIMER_TEXT (loaded via include_str! from resources/disclaimer/v1.md) + requires_re_acknowledgement(stored: Option<i32>) helper — backend half of COMPL-01
  - phalanx_domain::AccountKind enum with ONLY Demo variant — Live deliberately absent (COMPL-03 compile-time invariant)
  - phalanx_domain::DemoBroker { account_id, server } typed payload for Plan 00-05's confirm_demo_broker command
  - src-tauri/src/tests/trybuild.rs harness + compile_fail/no_live_kind.rs fixture + .stderr snapshot — proves AccountKind::Live is not constructible
  - scripts/audit-no-live-paths.ps1 CI audit — greps source for `live_unsafe`, `AccountKind::Live`, broker-live URL patterns, exits non-zero on any match outside the allow-list
  - .planning/compliance/metaeditor-eula-review.md template — DRAFT-PENDING-REVIEW, ready for Compliance + Legal to fill in
  - CI workflow extended with two new steps in the rust job — pwsh audit + cargo test --test trybuild
affects: [00-05 onboarding (consumes DISCLAIMER_VERSION + AccountKind + DemoBroker for the modal + demo-broker enrolment), Phase 3 GEN-09 (BLOCKED until COMPL-05 EULA review signs off), Phase 5 forward-test (AccountKind::Demo is the only legal kind to attach), Phase 6 release sign-off (deletion-failsafe audit must verify no Live variant snuck in)]

# Tech tracking
tech-stack:
  added:
    - trybuild 1.0.116 (dev-dep on phalanx-app for the COMPL-03 compile-fail harness)
    - tempfile 3 (dev-dep on phalanx-domain for the audit-script regression-detection integration test)
    - specta 2.0.0-rc.24 workspace dep on phalanx-domain (so AccountKind/DemoBroker derive specta::Type for tauri-specta TS bindings)
  patterns:
    - "Compile-time-absent invariant: enum without the forbidden variant + trybuild compile-fail proof + CI grep audit + match exhaustiveness — defense in depth, not a single layer"
    - "include_str! at compile time + i32 hand-bumped version constant + DB version column = bumpable disclaimer with no build-time hash discipline drift"
    - "Allow-listed audit paths: the audit script names every legitimate occurrence (account.rs doc comment, the compile-fail fixture itself, etc.) so a planted regression elsewhere always trips the audit"
    - "Falsifying integration test pattern for shell-script CI tools: copy script into tempdir, plant the regression source file, invoke pwsh from Rust, assert non-zero exit code — works for any future audit script Phalanx adds"

key-files:
  created:
    - phalanx/resources/disclaimer/v1.md
    - phalanx/src-tauri/crates/phalanx-domain/src/disclaimer.rs
    - phalanx/src-tauri/crates/phalanx-domain/src/account.rs
    - phalanx/src-tauri/crates/phalanx-domain/tests/audit_script.rs
    - phalanx/src-tauri/src/tests/trybuild.rs
    - phalanx/src-tauri/src/tests/compile_fail/no_live_kind.rs
    - phalanx/src-tauri/src/tests/compile_fail/no_live_kind.stderr
    - phalanx/src-tauri/src/tests/compile_fail/.gitkeep
    - phalanx/scripts/audit-no-live-paths.ps1
    - .planning/compliance/.gitkeep
    - .planning/compliance/metaeditor-eula-review.md
  modified:
    - phalanx/.github/workflows/ci.yml (two new steps: COMPL-03 audit + trybuild test)
    - phalanx/src-tauri/Cargo.toml (workspace COMPL-03 marker comment after [profile.dev])
    - phalanx/src-tauri/src/Cargo.toml (trybuild dev-dep with COMPL-03 marker comment)
    - phalanx/src-tauri/crates/phalanx-domain/Cargo.toml (specta workspace dep + tempfile dev-dep)
    - phalanx/src-tauri/crates/phalanx-domain/src/lib.rs (re-export account + disclaimer modules)

key-decisions:
  - "COMPL-03 enforced as a 4-layer defense: (1) workspace + host Cargo.toml have marker comments documenting that `live_unsafe` is intentionally absent and adding it requires sign-off; (2) AccountKind enum has Demo only — no runtime check is needed because the variant simply doesn't exist; (3) trybuild compile-fail fixture tries to construct AccountKind::Live and the harness asserts the file does NOT compile — CI runs this; (4) PowerShell audit script greps for `live_unsafe`, `AccountKind::Live`, `mt4live`, `OANDA live`, `IB Gateway Live` outside the explicit allow-list and exits non-zero on any match. Removing any one layer still leaves the other three; this is intentional belt-and-braces."
  - "Tests live at `src-tauri/src/tests/` (inside the host crate `phalanx-app`), NOT at `src-tauri/tests/` as the plan listed. The plan path doesn't match the cargo discovery rule for the host package — the host crate's manifest is at `src-tauri/src/Cargo.toml`, so its integration tests must live at `src-tauri/src/tests/`. Trybuild fixture path is relative to the host crate root, so the fixture loads at `tests/compile_fail/no_live_kind.rs` from cargo's POV."
  - "trybuild .stderr snapshot committed at `tests/compile_fail/no_live_kind.stderr`. Without it trybuild's first run prints the snapshot to a `wip/` dir and fails the test ('successfully created new stderr files'), demanding the human accept it. With it committed, trybuild matches the exact rustc error message verbatim. The snapshot is short (4 lines) and the E0599 wording for missing enum variants has been stable across rustc versions for years; brittleness is acceptable for the safety value this gives."
  - "Audit script implemented in PowerShell (per RESEARCH §5.2 — `pwsh ./scripts/audit-no-live-paths.ps1`). Windows GH Actions runners ship PowerShell 7 (`pwsh`) preinstalled. Local dev boxes typically have Windows PowerShell 5.1 (`powershell.exe`); the script is compatible with both. The Rust integration test that proves the audit catches a planted regression locates either pwsh or powershell.exe via PATH probe + `Command::new(candidate).arg('-Command').arg('exit 0')`."
  - "Audit allow-list explicitly includes `src-tauri/src/config.rs` because Plan 02 left a doc comment there explaining the COMPL-03 invariant ('non-demo accounts because the AccountKind::Live variant is not defined and feature `live_unsafe` does not exist'). That doc comment is load-bearing context for future readers — moving it would be worse than allow-listing the file."
  - "Disclaimer copy is the legally non-final placeholder. RESEARCH §5.1 + plan action note both say 'Final copy → Compliance review at Phase 0 sign-off'. The text contains the load-bearing 'demo accounts only' phrase (pinned by a unit test) so a careless edit can't strip the demo-only declaration. Compliance changes the wording at Phase 0 sign-off — DISCLAIMER_VERSION stays 1 unless the change is materially different from the placeholder."
  - "EULA review template path is `.planning/compliance/metaeditor-eula-review.md` at the REPO ROOT, not inside `phalanx/.planning/...` as the plan listed. The project's `.planning/` directory lives at the repo root (verified — `phalanx/.planning/` doesn't exist). Used the actual location."
  - "Pre-existing clippy warnings in phalanx-app (`result_large_err` x6 + `derivable_impls` x2) were exposed by the `--all-targets` flag now hitting more code paths after Plan 04's test files compile. These predate Plan 04 — visible at commit 0c51b5f under clippy 1.95. Out of scope for COMPL-03; should be addressed in a dedicated cleanup commit (Phase 6 polish or earlier)."

patterns-established:
  - "AccountKind contract for Plan 05 + Phase 5: `match account.kind { AccountKind::Demo => ... }` is the ONLY legal pattern — it's exhaustive on Demo because no other variant exists. There is no `if account.is_live()` runtime check because the absence IS the contract. Phase 5 forward-test attach loop reuses this exact pattern."
  - "Compliance gate template shape (for Phalanx + future projects): Status checkboxes / Question / Findings (per-clause quotes + analysis) / Risk Assessment table / Conclusion checkboxes / Conditions / Alternative-if-blocked / Sign-off / Audit trail / Notes-for-the-reviewer. Reusable for any vendor-tooling EULA review (Tickstory, Dukascopy, etc. in Phase 1+)."
  - "Trybuild integration test pattern for compile-time invariants: place harness at `tests/<name>.rs`, fixture at `tests/compile_fail/<scenario>.rs`, snapshot at `tests/compile_fail/<scenario>.stderr`. Harness is a single `#[test]` calling `trybuild::TestCases::new().compile_fail(...)`. CI runs via `cargo test --test <name>` after the standard `cargo nextest run --workspace` (nextest doesn't auto-run trybuild because trybuild orchestrates its own subprocess builds)."

requirements-completed: [COMPL-01, COMPL-03, COMPL-05]

# Metrics
duration: ~75min
completed: 2026-04-19
---

# Plan 00-04 Summary

**COMPL-01 + COMPL-03 + COMPL-05 — three compliance gates landed: disclaimer infrastructure (constant + text + bumping helper), demo-only as a compile-time invariant (no `live_unsafe` feature, no `AccountKind::Live` variant, trybuild compile-fail proof, PowerShell CI audit grep), and the MetaEditor EULA review template ready for Compliance + Legal sign-off.**

## Performance

- **Duration:** ~75 min (single agent, atomic commits per task; bulk of time in Task 2 trybuild + audit-script iteration)
- **Started:** 2026-04-19 (autopilot run 20260419-221845, immediately after Plan 00-03)
- **Completed:** 2026-04-19
- **Tasks:** 3 / 3
- **Files created:** 11
- **Files modified:** 5
- **Commits:** 3 atomic (one per task)

## Accomplishments

- **COMPL-01 satisfied** at the backend layer — `phalanx_domain::DISCLAIMER_VERSION = 1`, `DISCLAIMER_TEXT` loaded via `include_str!` from `resources/disclaimer/v1.md`, `requires_re_acknowledgement(stored: Option<i32>)` helper that returns true on first run OR when the stored version is older than the compiled-in constant. 6 unit tests pin the version-bump semantics + the load-bearing "demo accounts only" clause + non-empty body. Plan 00-05 will wire the modal UI + Tauri command + `compliance_log` write on acknowledgement using these primitives.

- **COMPL-03 satisfied** as a true compile-time invariant — NOT a runtime check:
  - `phalanx_domain::AccountKind` defines exactly ONE variant: `Demo`. The `Live` variant deliberately doesn't exist; `match account.kind` is exhaustive on Demo only; no `is_live()` runtime check is needed because the absence is the contract.
  - `src-tauri/src/tests/compile_fail/no_live_kind.rs` (driven by the trybuild harness in `tests/trybuild.rs`) tries `let _ = AccountKind::Live;` and the test asserts compilation FAILS with the exact E0599 "no variant or associated item named `Live`" message (snapshot pinned at `no_live_kind.stderr`). If anyone ever adds the variant, the test starts compiling and CI fails loudly.
  - `scripts/audit-no-live-paths.ps1` greps every `.rs/.ts/.tsx/.toml/.js/.jsx` source file for `live_unsafe`, `cfg(feature = "live_unsafe")`, `AccountKind::Live`, `mt4live`, `OANDA live`, `IB Gateway Live`, with an explicit allow-list for the legitimate doc-comment locations. Returns exit 1 on any forbidden match outside the allow-list.
  - Workspace + host `Cargo.toml` carry Compliance-mandated marker comments documenting that adding `live_unsafe = []` requires the COMPL-03 release sign-off + LIVE-01..04 reqs + Compliance + Legal review.
  - CI workflow extended with two new steps in the rust job: `pwsh ./scripts/audit-no-live-paths.ps1` and `cargo test --manifest-path src-tauri/Cargo.toml --test trybuild`.

- **COMPL-05 satisfied** as a written deliverable — `.planning/compliance/metaeditor-eula-review.md` template at the documented path, marked `DRAFT-PENDING-REVIEW`, with all required sections (Question / Findings / Risk Assessment / Conclusion / Conditions / Alternative-if-blocked / Sign-off / Audit trail / Notes-for-the-reviewer). Ready for Compliance + Legal to fill in. **Blocks Phase 3 GEN-09 until signed off.**

- **Generator look-ahead lint stub from Plan 00-01 verified wired in CI** — the existing `cargo run -p phalanx-mql4-gen --bin lint` step is unchanged; Plan 04 didn't need to touch it.

## Task Commits

Each task committed atomically on `autopilot/20260419-221845`:

1. **Task 1: COMPL-01 disclaimer copy + version constant + helper** — `94d5f08` (feat)
2. **Task 2: COMPL-03 demo-only as compile-time invariant** — `0f17158` (feat)
3. **Task 3: COMPL-05 MetaEditor EULA review template** — `e34e608` (feat)

## Files Created/Modified

### COMPL-01 disclaimer infrastructure (Task 1)
- `phalanx/resources/disclaimer/v1.md` — placeholder copy ready for Compliance review at Phase 0 sign-off; contains the load-bearing "demo accounts only" clause + the compile-time-omitted live-broker declaration that mirrors COMPL-03
- `phalanx/src-tauri/crates/phalanx-domain/src/disclaimer.rs` — `DISCLAIMER_VERSION` constant + `DISCLAIMER_TEXT` (`include_str!` from the resources file, 4-level relative path mirrors the methodology validator pattern from Plan 00-03) + `requires_re_acknowledgement(stored: Option<i32>) -> bool` helper + 6 unit tests
- `phalanx/src-tauri/crates/phalanx-domain/Cargo.toml` — added `specta` workspace dep (for AccountKind + DemoBroker derive)
- `phalanx/src-tauri/crates/phalanx-domain/src/lib.rs` — re-export `disclaimer::*`

### COMPL-03 compile-time invariant (Task 2)
- `phalanx/src-tauri/crates/phalanx-domain/src/account.rs` — `AccountKind { Demo }` enum (Live deliberately absent) + `DemoBroker { account_id, server }` struct + 5 unit tests (constructor, snake_case ser/de, exhaustive-match, DemoBroker JSON round-trip)
- `phalanx/src-tauri/src/tests/trybuild.rs` — trybuild harness with one `#[test] fn no_live_account_kind_compiles_fail`
- `phalanx/src-tauri/src/tests/compile_fail/no_live_kind.rs` — the fixture: `let _ = AccountKind::Live;` MUST fail to compile
- `phalanx/src-tauri/src/tests/compile_fail/no_live_kind.stderr` — committed snapshot of the expected E0599 error
- `phalanx/scripts/audit-no-live-paths.ps1` — PowerShell audit script with forbidden-pattern list + allow-list + planted-regression resilience
- `phalanx/src-tauri/crates/phalanx-domain/tests/audit_script.rs` — falsifying integration test that plants `cfg(feature = "live_unsafe")` in a tempdir and asserts pwsh-invoked audit exits non-zero (marked `#[ignore]` for dev boxes lacking pwsh; CI windows-latest has pwsh preinstalled)
- `phalanx/src-tauri/Cargo.toml` — workspace COMPL-03 marker comment after `[profile.dev]`
- `phalanx/src-tauri/src/Cargo.toml` — added `trybuild = "1"` dev-dep with COMPL-03 marker comment
- `phalanx/src-tauri/crates/phalanx-domain/Cargo.toml` — added `tempfile = "3"` dev-dep
- `phalanx/src-tauri/crates/phalanx-domain/src/lib.rs` — re-export `account::*`
- `phalanx/.github/workflows/ci.yml` — two new steps in the rust job (after `cargo deny`, before the lint stub): COMPL-03 audit + trybuild test

### COMPL-05 EULA review template (Task 3)
- `.planning/compliance/.gitkeep` — reserves the directory for future per-feature compliance reviews
- `.planning/compliance/metaeditor-eula-review.md` — DRAFT-PENDING-REVIEW template ready for Compliance + Legal sign-off; blocks Phase 3 GEN-09 until closed

## Verification

| Check | Result |
|-------|--------|
| `cargo build --workspace` | Pass (~22s warm) |
| `cargo nextest run --workspace` | 46/46 pass (was 34 before plan 04; +12 new tests across disclaimer + account + trybuild) + 2 ignored (audit-script) |
| `cargo test --manifest-path src-tauri/Cargo.toml --test trybuild` | 1/1 pass (compile-fail asserted; no_live_kind.rs failed to compile as expected) |
| `powershell.exe scripts/audit-no-live-paths.ps1` (clean repo) | Exit 0 — "COMPL-03 audit clean: no live-broker code paths detected." |
| Audit script catches planted `cfg(feature = "live_unsafe")` regression | Exit 1 — verified locally + in `tests/audit_script.rs` (ignored test that runs green when invoked with `--ignored`) |
| EULA review template at expected path | `.planning/compliance/metaeditor-eula-review.md` exists, marked DRAFT-PENDING-REVIEW, has Sign-off section |
| `phalanx_domain` exports `DISCLAIMER_VERSION + DISCLAIMER_TEXT + requires_re_acknowledgement + AccountKind + DemoBroker` | Pass — confirmed via `cargo doc --no-deps -p phalanx-domain` (visible in re-export list) |
| `Cargo.toml` defines NO `live_unsafe` feature | Pass — workspace `Cargo.toml` and host `src/Cargo.toml` both have only `default = []` + the marker comment |
| CI workflow runs both audit + trybuild on every commit | Pass — verified two new steps inserted in rust job between `cargo deny` and `Generator look-ahead lint stub` |

## Decisions Made

See `key-decisions:` in the frontmatter for the full list. Highlights:

1. **4-layer defense for COMPL-03** — Cargo.toml comments + missing variant + trybuild proof + audit grep. Deliberate redundancy; removing any one still leaves three.
2. **Tests live at `src-tauri/src/tests/`**, not `src-tauri/tests/` as the plan listed. The host crate's manifest is at `src-tauri/src/Cargo.toml`, so cargo discovers integration tests at `src-tauri/src/tests/`. Plan path was wrong; used the actual location.
3. **`.stderr` snapshot committed** for the trybuild fixture. Without it trybuild fails on first run; with it CI matches the exact rustc error verbatim.
4. **PowerShell audit, not bash** — RESEARCH §5.2 prescribed pwsh; Windows GH Actions runners ship pwsh preinstalled; the Rust integration test probes for both pwsh and powershell.exe to support local dev boxes.
5. **Allow-list `config.rs`** in the audit because Plan 02 left a load-bearing doc comment there explaining the COMPL-03 invariant.
6. **EULA template path is `.planning/compliance/...` at the repo root**, not `phalanx/.planning/...` as the plan listed.

## Deviations from Plan

Three minor — all documented above:

1. **Test directory location** — `src-tauri/tests/` → `src-tauri/src/tests/` (host crate package boundary).
2. **EULA template path** — `phalanx/.planning/compliance/...` → `.planning/compliance/...` (repo root).
3. **Audit script allow-list** — added `src/config.rs` (Plan 02 doc comment), `tests/audit_script.rs` (the falsifying test that legitimately plants the regression), `src/disclaimer.rs` (the disclaimer copy mentions "live broker" once). Plan listed only the explicitly-anti-Live files; the allow-list grew minimally to keep the audit zero-noise.

## Issues Encountered

1. **trybuild's first run fails without a `.stderr` snapshot.** The harness writes a `wip/no_live_kind.stderr` file and panics with "successfully created new stderr files". Fixed by moving the generated snapshot to `tests/compile_fail/no_live_kind.stderr` and committing it. Subsequent runs match exactly.

2. **PowerShell `$matches` is an automatic variable.** Initial draft of the audit script used `$matches = [regex]::Matches(...)` which silently broke the loop in PS 5.1. Renamed to `$regexMatches`. Caught by `powershell.exe -ExecutionPolicy Bypass -File ...` parser error; fixed before committing Task 2.

3. **PowerShell em-dash + en-dash characters tripped PS 5.1's parser** under the default UTF-16 LE expectation. Replaced em-dashes (`—`) with ASCII colons (`:`) in the script body. Fixed before committing.

4. **Pre-existing clippy warnings exposed.** `--all-targets` started catching `result_large_err` (6) + `derivable_impls` (2) in `phalanx-app` after Plan 04's test files made cargo lint reach more code paths. These predate Plan 04 — visible at commit 0c51b5f under clippy 1.95. Out of scope for this plan; should be addressed in a dedicated cleanup commit.

5. **Audit script caught its own integration test file.** `tests/audit_script.rs` plants `cfg(feature = "live_unsafe")` strings on purpose to test the audit. Allow-listed.

6. **Test dir layout vs plan.** Plan put trybuild + compile_fail files under `src-tauri/tests/`, but the host crate (`phalanx-app` at `src-tauri/src/`) auto-discovers integration tests at `src-tauri/src/tests/`. Cargo error: "no test target named `trybuild` in default-run packages". Moved files to the correct location.

No regressions, no work lost; commits are linear and atomic.

## Pre-existing Tech Debt Surfaced

Two pre-existing clippy issue clusters in `phalanx-app` are now visible because `--all-targets` reaches more compilation units after Plan 04 added the test directory:

- `result_large_err` (6 occurrences in `config.rs`, `logging.rs`, `services/storage_safety.rs`, `lib.rs`) — `AppError` is now ≥208 bytes after Plan 03 added the `Methodology(#[from] phalanx_methodology::MethodologyError)` variant. Fix: box the large variants or shrink them.
- `derivable_impls` (2 occurrences in `config.rs:36, 59`) — manual `impl Default for {Config, ScoringConfig}` that could be `#[derive(Default)]`. Trivial fix.

Both are CI-blocking under `cargo clippy --workspace --all-targets -- -D warnings`. Plan 00-04 verification used `cargo nextest run` + the targeted trybuild + the audit script (per the plan's `<verify>` block, not clippy). Suggest a small cleanup commit before Plan 00-05 ships.

## Next Phase Readiness

Plan 00-05 (onboarding wizard) is unblocked and consumes:

**Disclaimer surface:**
- `phalanx_domain::DISCLAIMER_VERSION` — compare against `app_settings.disclaimer_version` (from Plan 02). If `requires_re_acknowledgement(stored)` returns true, route to `OnboardingStep::Disclaimer`.
- `phalanx_domain::DISCLAIMER_TEXT` — render via the modal markdown viewer.
- `phalanx_domain::requires_re_acknowledgement(Option<i32>)` — pure helper, no DB I/O; call from the disclaimer-gate hook.
- The `acknowledge_disclaimer(state)` Tauri command Plan 05 builds should: (a) call `phalanx_repository::settings::set_disclaimer_acknowledged(&state.db, Utc::now(), DISCLAIMER_VERSION)`, (b) write to `compliance_log` with `event_type = "disclaimer_acknowledged"` + the version + the timestamp.

**Demo broker contract:**
- `phalanx_domain::AccountKind::Demo` — only legal kind. `match account.kind { AccountKind::Demo => ... }` is the canonical pattern.
- `phalanx_domain::DemoBroker { account_id: String, server: String }` — typed payload for `confirm_demo_broker` command. Plan 05's command signature should be `async fn confirm_demo_broker(state: State<AppState>, broker: DemoBroker) -> Result<(), AppError>`.
- The Server-= substring check + broker-name dictionary lookup happens INSIDE the command body (Plan 05's responsibility); the type system already enforces "no Live kind exists".

**For Phase 3 (blocked):**
- COMPL-05 EULA review must close before GEN-09 ships. Template at `.planning/compliance/metaeditor-eula-review.md` is ready for human Compliance + Legal sign-off. Surface this in `STATE.md` Pending Todos / Blockers.

**For Phase 5 (forward-test):**
- The same `AccountKind::Demo`-only contract applies to the forward-test attach loop. The compile-time invariant means Phase 5 can write `match account.kind { Demo => attach() }` with no risk of a Live branch ever being added without sign-off.

**For Phase 6 (release):**
- The deletion-failsafe audit should verify `scripts/audit-no-live-paths.ps1` still exits 0 against the final binary's source tree. If it doesn't, sign-off cannot proceed.

No blockers identified for Plan 00-05.

---

*Phase: 00-foundation-compliance-gates*
*Completed: 2026-04-19*
