# Phase 3: MQL4 EA Generator (with look-ahead lint) - Context

**Gathered:** 2026-04-20
**Status:** Ready for planning

<domain>
## Phase Boundary

Render compilable `.mq4` files from `(Methodology, TraderSpec)` pairs. Safety gates make look-ahead bias and unsafe risk patterns impossible to ship — the look-ahead lint is built BEFORE the first real template body. Phalanx writes generated `.mq4` files to the user's MT4 Experts folder via atomic write; the user owns the compile step via their existing Python-based MQL4 compile pipeline (GEN-09 rescope).

**In scope for Phase 3:** lint crate + generator engine + one REAL template (donchian-breakout) + magic-number allocator + Generate-Single-EA UI + all supporting infrastructure. Remaining 7 starter methodologies stay as placeholder `.tera` files (their bodies land in Phase 3.1).

**Out of scope:** batch orchestration (Phase 4), forward-testing (Phase 5), backfill of the other 7 template bodies (Phase 3.1), MetaEditor compile invocation (superseded — user's responsibility).

</domain>

<decisions>
## Implementation Decisions

### Look-ahead lint architecture (GEN-02, GEN-03, GEN-12)

- **Crate graph:** dedicated `phalanx-mql4-lint` pure crate. `phalanx-mql4-gen` depends on it. Matches the pure-crate pattern of `phalanx-scoring` + `phalanx-tournament`.
- **Enforcement point:** CI-only. A `cargo run -p phalanx-mql4-lint -- templates/` step in CI blocks every PR. **GEN-02 text to be amended** to remove "and on every generation" — templates are checked into the repo, CI catches every change, re-linting post-render is re-checking already-linted bytes (Musk Step 2: delete the process).
- **Output shape:** Rust-diagnostic style. `LintFinding { file: PathBuf, line: u32, col: u32, span: Range<usize>, rule_id: &'static str, message: String, suggestion: Option<String> }`. Serialises via serde for future IPC; `Display` impl formats one-per-line for CI logs.
- **Rule set (Phase 3 shipping):**
  - Banned tokens in signal sections: `Close[0]`, `Open[0]`, `High[0]`, `Low[0]`, `iClose(..,0)`, `Bid`, `Ask`, `Volume[0]` (GEN-02 baseline)
  - Multi-timeframe lookups must use `iBarShift`, never literal `0` (GEN-03)
  - Off-by-one shift: `shift` argument must be `>= 1` in signal sections — parses shift expression symbolically, rejects literal 0 and negatives (catches `int shift = 0; ... iClose(Symbol(), 0, shift)`)
  - `OrderSend` without explicit StopLoss argument — **added by roundtable**; Phalanx's "no fantasy risk profiles" thesis at the generator layer (structural-risk-filter analogue)
- **Tera interpolation bypass resolved at the schema layer, not post-render:** add `shift_literal` parameter kind to the methodology JSON Schema. Any methodology variable that flows into a `shift` position must be declared `kind: shift_literal`, which enforces integer-only + `min: 1` at schema validation time. Template authors cannot pipe free-form strings or floats into `shift` slots — the schema rejects it. **This is a v1 schema extension point (add-only, not breaking).**

### Generated EA file contract (GEN-04, GEN-06, GEN-07, GEN-08, GEN-10)

- **Metadata header:** MQL4 comment block at top of file. No sidecar JSON. Machine-parseable via stable `//#phalanx key: value` delimiter lines. Fields:
  - `methodology_id`, `methodology_version`
  - `trader_spec_fingerprint` (hash of sorted trader-spec fields)
  - `generator_version` (cargo-pkg-version of `phalanx-mql4-gen`)
  - `scoring_formula_version: 1` (references `SCORING_FORMULA_VERSION` const from Plan 02-01)
  - `disclaimer_version` (references `DISCLAIMER_VERSION` const from Plan 00-04 — audit trail for disclaimer text changes)
  - `mt4_build_target` (e.g., `1380` — forensic correlation if MT4 updates)
  - `generated_at` (RFC 3339 UTC)
  - `magic_number` (from allocator)
- **Synthetic-curve disclaimer (exact wording, locked):** `"SYNTHETIC CURVE — This EA was generated from a methodology template. Backtest and forward-test results on real broker data will differ from any synthetic curves shown at generation time. Past performance is not indicative of future results."`
- **Extern inputs:** only free parameters declared in the methodology YAML (capped at 5 per TOURN-08). Defaults come from the trader spec's parameter values. Non-free/derived values are baked into the rendered code. Keeps the MT4 Inputs panel short and honest.
- **Risk-mgmt block:** inlined into each `.mq4`, bracketed by sentinel comments `//#phalanx risk-block-begin` ... `//#phalanx risk-block-end`. Each EA is fully self-contained. Includes: ATR-based position sizing, ATR-based stop-loss, max position cap, daily + total drawdown halt, weekend close + Friday-cutoff filter, news-blackout window, broker GMT-offset input, broker min/max lot clamp (GEN-04, GEN-06, GEN-07).
- **Write path:** `MT4/Experts/EA_{TraderName}_{methodology_slug}.mq4` (flat, directly in MT4 Experts root, matching ROADMAP success criterion 1 literal).
- **Atomic write:** tempfile + `sync_all` + rename pattern — reuses `phalanx-methodology::save_atomic` pattern established in Plan 02-01.

### Magic-number allocator (GEN-05)

- **Transaction shape:** claim-with-purpose table. `magic_numbers (magic INTEGER PRIMARY KEY, trader_id TEXT, methodology_id TEXT, ea_filename TEXT, generated_at TIMESTAMP, revoked_at TIMESTAMP NULL)`. Namespace `8_000_000..8_999_999`. `INSERT` selects next unused + `UNIQUE` enforces single-owner. Full audit trail answers "which EA uses magic 8000042?" at any time.
- **Reclamation:** never reclaim. 1M slots at 100 EAs/day is 27 years. Mark `revoked_at=timestamp` on EA delete but never reuse the number. Eliminates crash-recovery races and "old EA still running with magic X somewhere" ghosts.
- **Exhaustion canary:** allocator panics loudly at 90% exhaustion (900k claimed) — leak visibility per Security Engineer guidance.
- **Pre-scan MT4/Experts/ on first run:** parses every `.mq4` under the user's MT4 Experts folder looking for `magic = NNNN` / `Magic = NNNN` literals (case-insensitive, any assignment form). Inserts reservations with synthetic `trader_id='external'` into `magic_numbers`. Allocator skips these.
  - **Hardening (Security Engineer):** byte-limit per file (e.g., 2MB), wall-clock timeout (e.g., 500ms/file), malformed-file-tolerant (skip + log to `tracing::warn`, don't panic). Parses regex-only, never executes or includes the file.
  - **Re-run:** one-time on first launch + on-demand via a Settings button (if user adds externally-created EAs).
- **UI visibility:** surface magic number in the Generate EA result toast ("Written (magic: 8000042)") and in the EA detail panel. Not in the leaderboard column (clutter). Matches where MT4 itself surfaces magic (Inputs panel).

### Generate Single EA UI (GEN-11)

- **Syntax highlighter:** Monaco with custom MQL4 Monarch grammar. Monaco is already bundled for YAML editing (Plan 02-04). MQL4 Monarch grammar ported from open-source MT4 VSCode plugins (~200 lines). Read-only mode for preview. One highlighter across the app.
- **Preview UX:** dedicated `/generate` route with two-pane layout. Left pane: methodology selector + trader-spec form (free-parameter values, existing registry integration). Right pane: live-rendered `.mq4` preview via Monaco (read-only). Bottom bar: target path + Generate button. Matches the Methodology Editor pattern users learned in Plan 02-04.
- **Accessibility:** preview pane keyboard-reachable (Tab order); Monaco read-only still allows Copy. Confirm modal is required (WCAG — one-click write would be an accidental-action trap).
- **Confirm-to-write flow:** confirm modal on Generate click. Displays:
  - Absolute target path (full resolved path; spot path-traversal attempts)
  - Magic number that will be assigned (allocated via transaction before render, rolled back if user cancels)
  - Write size in bytes
  - `[Write]` + `[Cancel]` buttons
- **Post-write:** toast "EA_Alice_donchian.mq4 written to MT4/Experts/ (magic: 8000042). Open MT4/Experts/ folder?" with an Open Folder button.

### Phase 3 template coverage (vertical-slice discipline)

- **Phase 3 ships ONE real MQL4 template: `donchian-breakout.v1.tera`** — the sample established in Plan 00-03. The other 7 starter methodologies retain their Plan 02-01 placeholder `.tera` files.
- **Rationale:** per PROJECT.md vertical-slice discipline ("ship one trader → one MT4 report → one scored row before the second methodology"), the Phase 3 vertical slice is one trader → one methodology → one compilable EA. Shipping all 8 template bodies in Phase 3 is Musk Step 2 delete fail.
- **Phase 3.1 formalized:** ROADMAP.md will gain a **Phase 3.1 row** during `/gsd:plan-phase 3` for "backfill remaining 7 methodology template bodies + byte-identical snapshot coverage × supported symbols". ROADMAP success criterion 4 (byte-identical snapshot for every starter methodology × every supported symbol) is re-targeted to Phase 3.1, not Phase 3. QA `verify_phase_goal` then checks criterion 4 against Phase 3.1.
- **Snapshot harness designed for 8×N from day one** (QA Engineer): even though only 1×N is populated in Phase 3, the harness is parameterised over methodology slug + symbol so Phase 3.1 backfill doesn't require harness rewrite.

### Claude's Discretion

- Monaco Monarch grammar implementation details (token classes, which keywords highlight how)
- Exact sentinel-comment format for risk block bracketing (beyond using `//#phalanx risk-block-begin`/`-end`)
- Pre-scan regex exact form (as long as it matches case-insensitive `magic` assignments)
- Internal `LintFinding` Display format for CI (one-per-line rule is the only hard constraint)
- Trader-spec fingerprint algorithm (SHA-256 of canonicalised JSON is the obvious default)
- How the `/generate` route is slotted into MainAppShell tab set (new tab vs nested)

</decisions>

<specifics>
## Specific Ideas

- "Like Plan 02-04's Methodology Editor two-pane" — the `/generate` route mirrors that layout pattern.
- "Like Rust compiler diagnostics" — the lint output shape is modelled on `rustc`'s file:line:col + suggestion form.
- "No fantasy risk profiles at the generator layer" — the OrderSend-no-SL rule is the generator-layer analogue of the scoring engine's structural-risk filter.
- "Vertical slice: one trader → one methodology → one compilable EA" — from PROJECT.md, applied to Phase 3 scope.
- The user has an existing Python-based MQL4 compile pipeline they run separately. Phalanx writes the `.mq4`; the user compiles. This is a confirmed preference (see user memory) — do NOT propose re-adding `metaeditor.exe` invocation in Phase 3 plans.

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets

- **`phalanx-methodology::save_atomic`** (Plan 02-01) — tempfile + sync_all + rename. GEN-08 uses the same pattern for `.mq4` atomic writes.
- **`phalanx-methodology::MethodologyRegistry`** (Plan 02-01) — `Arc<RwLock<HashMap<Id, Methodology>>>` + per-id save mutex. The generator reads methodologies through this registry (no direct YAML reads in the generator).
- **`SCORING_FORMULA_VERSION: u32 = 1`** (Plan 02-01, locked) — emitted into the EA metadata header.
- **`DISCLAIMER_VERSION: i32 = 1`** (Plan 00-04) — emitted into the EA metadata header (references same const the onboarding gate reads).
- **Monaco YAML editor setup** (Plan 02-04) — `src/methodology/monacoSetup.ts` + FormMode/YamlMode two-pane layout. The `/generate` route clones the two-pane primitive.
- **Tera workspace dep** — already pinned; no new template engine add.
- **8 placeholder `.tera` files** at `phalanx/templates/mql4/` (Plan 02-01 Task 2) — each ships an empty template body. Phase 3 fills `donchian-breakout.v1.tera` with real MQL4; the other 7 stay placeholder until Phase 3.1.
- **`specta::Type` via String deferral** (Plan 00-05 pattern) — for any generator error that crosses IPC, defer to `<String as specta::Type>::definition` to avoid opaque-error IPC noise.
- **Wave-2 pre-declared placeholder pattern** (Plan 02-01) — if Phase 3 has parallel plans, pre-declare touch-point files in a wave-1 plan so wave-2 plans can overwrite-via-Write without merge conflict.
- **MT4 Experts folder path in `app_settings`** (ONBOARD-02, Phase 0) — already captured at onboarding; GEN-08 reads it.

### Established Patterns

- **Pure-crate discipline** — `phalanx-mt4-parser`, `phalanx-scoring`, `phalanx-tournament` are all pure (no I/O). `phalanx-mql4-gen` + `phalanx-mql4-lint` follow the same pattern; service layer wraps for the host.
- **Runtime-checked `sqlx::query`** — `.sqlx/` offline cache stays empty per Plan 00-02 discipline. `magic_numbers` + `ea_files` tables use `query(...).bind(...)` throughout.
- **Forward-only migrations** — `migrations/20260420040000_generator.sql` (or similar) adds `magic_numbers` + `ea_files`. Never edit a shipped migration.
- **tauri-specta event type-marker pattern** (Plan 01-03) — for any `generate-progress` or `ea-written` event payload, register a `_<event>_type_marker()` no-op command so specta emits the TS type in `bindings.ts`.
- **`#[serde(deny_unknown_fields)]`** on all generator input model structs — matches the discipline established in Plan 00-03.
- **Per-id save mutex pattern** (Plan 02-01) — if the generator needs per-EA serialisation (e.g., to prevent two concurrent generates to the same output filename), reuse the `Arc<tokio::sync::Mutex<()>>` per-id from `std::sync::Mutex<HashMap<Id, Arc<Mutex>>>` get-or-insert.

### Integration Points

- **New crate:** `phalanx/src-tauri/crates/phalanx-mql4-lint/` (pure).
- **New crate:** `phalanx/src-tauri/crates/phalanx-mql4-gen/` (pure; depends on phalanx-mql4-lint + phalanx-methodology + phalanx-domain).
- **New host service:** `phalanx/src-tauri/src/services/generate.rs` + `phalanx/src-tauri/src/commands/generate.rs`.
- **New repository module:** `phalanx/src-tauri/crates/phalanx-repository/src/magic_numbers.rs` + `ea_files.rs`.
- **New migration:** `phalanx/src-tauri/migrations/20260420040000_generator.sql` (or similar timestamp) — creates `magic_numbers` + `ea_files` tables.
- **AppState extension:** `pub magic_allocator: Arc<MagicAllocator>` alongside existing `registry`.
- **AppError variants:** `AppError::Generator`, `AppError::Lint`, `AppError::MagicExhausted` (panic replacement for graceful error).
- **New frontend route:** `phalanx/src/generate/GenerateView.tsx` + two-pane layout (reuses Monaco setup from `src/methodology/monacoSetup.ts`).
- **MainAppShell tab:** add "Generate" tab alongside existing Lab / Methodology / Tournament.
- **Methodology schema extension:** `phalanx-methodology::Parameter` gains `shift_literal` variant with integer-only + `min: 1` constraint at JSON Schema level. `_schema.v1.json` extended (add-only).
- **Lint CI step:** `.github/workflows/ci.yml` (or equivalent) gains a "lint mql4 templates" job running `cargo run -p phalanx-mql4-lint -- phalanx/templates/mql4/`.
- **ROADMAP.md edits (planner handles):** (a) amend GEN-02 text — remove "and on every generation"; (b) add Phase 3.1 row for template backfill.

</code_context>

<expert_review>
## Expert Roundtable Review

**Panel (7 of 42 available roles):**
- Trading Systems Engineer (Lead) — MQL4, look-ahead, risk mgmt, magic-number collision
- Backend Architect (Challenger) — crate graph, GEN-02 drift
- Security Engineer (Challenger) — lint-as-safety-net, magic-number collision
- QA Engineer (Challenger) — coverage scope carve-out
- Frontend Architect (Domain) — Monaco MQL4 grammar, preview UX
- Compliance & Legal Specialist (Domain) — disclaimer, GEN-09 rescope
- Chief Architect (Synthesizer) — vertical-slice discipline

**Validated:** All 13 original decisions (dedicated lint crate, CI-only, Rust-diagnostic output, off-by-one shift rule, MQL4 comment-block header, only free params extern, inline risk block with sentinel, flat MT4/Experts/ write, claim-with-purpose allocator, never-reclaim, pre-scan external magics, Monaco+custom grammar, two-pane route, confirm modal, donchian-only coverage).

**Revised / Added:**
1. **OrderSend-no-SL lint rule added** — Trading Systems Engineer + Security Engineer insisted this is load-bearing for Phalanx's "no fantasy risk profiles" thesis, not scope creep.
2. **`shift_literal` parameter kind added to methodology schema** — resolves Tera interpolation bypass (variables in shift positions) at schema level, not post-render lint. Schema v1 extension point (add-only, not breaking).
3. **Phase 3.1 formalized in ROADMAP.md** — shipping donchian-breakout only in Phase 3 defers ROADMAP success criterion 4; Phase 3.1 makes this a scheduled artefact. QA verify_phase_goal checks criterion 4 against Phase 3.1.
4. **Confirm modal displays absolute path + magic number + write size** — Security Engineer + Frontend Architect: no surprises, spot path-traversal, see exact bytes going to disk.
5. **Metadata header carries `mt4_build_target` + `disclaimer_version`** — Compliance & Legal: forensic correlation if MT4 updates + audit trail for disclaimer text changes.
6. **Exact synthetic-curve disclaimer wording locked** — Compliance & Legal, embedded above under Generated EA file contract.

**New recommendations:**
- Snapshot harness designed for 8×N from day one (QA) — only 1×N populated in Phase 3, but parameterised over methodology × symbol so Phase 3.1 backfill doesn't rewrite the harness.
- Pre-scan parser hardened: per-file byte limit, wall-clock timeout, malformed-file-tolerant (Security).
- Magic-allocator panics at 90% namespace exhaustion (Security) — leak canary.

**Warnings:**
- `shift_literal` schema addition is a v1 extension point — document in this CONTEXT.md so the Phase 2 schema freeze contract is auditable. Not a breaking change (add-only).
- ROADMAP.md edits needed during `/gsd:plan-phase 3`: (a) amend GEN-02 text to CI-only; (b) add Phase 3.1 row for backfill. These are CONTEXT.md-driven changes the planner makes before emitting plans.

</expert_review>

<deferred>
## Deferred Ideas

- **Template pre-commit hook** — nice-to-have, user explicitly rejected for Phase 3. Add to backlog if CI catches authoring mistakes too late in practice.
- **`build.rs` template sanity-check** — zero runtime cost but couples build to template set. Rejected for Phase 3; revisit in Phase 3.1 if template-author velocity demands faster feedback than CI.
- **Missing `RefreshRates()` lint rule** — stale-quote bug. Valid concern, but out of scope for Phase 3 rule set per user choice; defer to post-Phase 3.1 hardening.
- **Magic-number literal ban rule** — ensures EAs can't hard-code a magic instead of using the allocator. Useful for externally-authored templates but out of scope for Phase 3 (current 8 templates are all generator-owned).
- **ATR-block sentinel presence check as a lint rule** — canary that catches template edits stripping the risk block. Defer until post-Phase 3.1 when multiple templates exist and the risk block actually varies.
- **Backfill of 7 remaining template bodies** — Phase 3.1 scope (formalized above).
- **Post-render lint pass on generated output** — rejected in favour of schema-level `shift_literal` constraint. Revisit only if Tera interpolation bypass turns up a second vector the schema can't catch.
- **MQL5 / MetaTrader 5 generator track** — out of v1 per PROJECT.md + FEATURES.md Saying-No section. Pre-v2 only.
- **DLL / socket bridge to MT4** — out of v1 per STACK.md Saying-No section.
- **"Generate for all methodologies" batch UI** — Phase 4 scope (batch orchestration).

</deferred>

---

*Phase: 03-mql4-ea-generator*
*Context gathered: 2026-04-20*
