# Phase 0: Foundation + Compliance Gates - Context

**Gathered:** 2026-04-19
**Status:** Ready for planning

<domain>
## Phase Boundary

Scaffold the Tauri/Rust/React app, freeze the methodology JSON Schema, stand up the disclaimer + demo-only compliance gates, and ship the onboarding wizard so the app is technically able to run a Tournament-grade backtest. Foundation only — no MT4 parsing, no methodology editor, no MQL4 generation, no scoring. Those are Phase 1+.

Requirements covered: FOUND-01..07, ONBOARD-01..05, COMPL-01, COMPL-03, COMPL-05, QUAL-01..05.

</domain>

<decisions>
## Implementation Decisions

### MQL4 Template Engine

- **Tera (runtime templates)**, not askama. New methodology = edit YAML + ship a new `.tera` file, no Rust recompile required. Critical for the in-app methodology editor (METHOD-06 in Phase 2) and for the user-editable YAML registry (METHOD-01).
- **Templates live in `templates/mql4/` in the repo**, versioned in git, bundled in app install. Not user-editable. Schema-validated at startup.
- **1:1 binding** — each methodology YAML declares a `template:` field referencing exactly one `.tera` file. No family defaults, no composable fragments. Simple, explicit, debuggable.
- **Look-ahead lint runs in BOTH CI and runtime.** CI catches regressions in checked-in templates on every commit. Runtime catches anything weird from user-edited methodologies or rendering edge cases. The lint pass itself is built in Phase 0 as part of the test infrastructure (so it's ready when Phase 3 generator phase begins).

### Onboarding UX

- **Strict first-run gate.** User cannot reach the main app until: (1) disclaimer acknowledged, (2) MT4 paths confirmed via assisted scan + user accept, (3) demo broker designated (live accounts rejected at this gate), (4) sample fixture imported (one-click).
- **Tickstory + Dukascopy wizard fires on first Tournament-mode use, not at first run.** Lab mode is fully usable with whatever tick quality MT4 has. Tournament mode cannot proceed without the wizard completing.
- **No skip ever** on disclaimer or demo-broker designation. Both are non-skippable, re-shown on every reset/migration. Cannot operate the app without them.
- **One-click sample fixture import** during onboarding. Bundle one representative `.htm` (single-broker, well-formed) so the user lands in the populated Lab view within seconds of finishing onboarding. Demonstrates the full pipeline immediately.

### MT4 Path Detection

- **Assisted scan** of known locations: `C:/Program Files (x86)/`, `%APPDATA%/MetaQuotes/Terminal/`, `%USERPROFILE%/AppData/Roaming/MetaQuotes/`. Detected installs presented as cards for user to confirm or reject. Manual file-picker fallback always available.
- **One primary MT4 install** for v1. User picks one during onboarding. Multi-install support deferred (would be a v1.x add-on, not v2-scale).
- **Strict path validation** when user confirms: `Experts/` folder writable, `tester/files/` exists, `terminal.exe` present, MT4 build version readable. Reject with actionable error if any check fails. No "lazy" or sample-write modes for v1.
- **Detect-on-launch path drift.** Validate stored paths every app launch. If broken, show notification + 'Reconfigure MT4' link in Settings. Don't break the app, do block writes/reads until reconfigured.

### Window Chrome

- **Frameless + custom Phalanx titlebar.** `decorations: false` in tauri.conf.json + custom titlebar component with drag region. On-brand serif/gold/dark aesthetic. Budget ~1 day for resize/snap/multi-monitor edge cases — this is a known-cost decision.
- **1600×1000 default**, resizable, persist position + size across launches. Min 1280×800.
- **No system tray.** Standard taskbar app. Closing the window quits the app. Simpler model. No background work in v1; revisit in v2 if forward-test poller wants tray presence.
- **Single window.** All views (Floor, Leaderboard, Trader Detail, Strategy Lab, Tournament, Live Book, Hall of Fame, Methodology Editor, Settings) in one window with internal navigation. Matches prototype's single-page model. Multi-window deferred — tackles real demand instead of speculative flexibility.

### Claude's Discretion

- Exact custom-titlebar component design (drag-region size, button styles) within Phalanx visual identity
- Specific Tera template syntax conventions (whitespace, control flow style)
- Tracing log format and rotation specifics (within "daily rotation" constraint)
- Cargo workspace internal structure beyond the seven crates already specified
- CI workflow file layout (GitHub Actions assumed unless project decides otherwise)
- Test fixture file format details for parser snapshot tests (insta defaults assumed)
- MetaEditor EULA review write-up format — the deliverable is a sign-off note in `.planning/`, exact format up to planner

</decisions>

<specifics>
## Specific Ideas

- The frameless titlebar should evoke the Phalanx logo aesthetic — serif italic display, gold accent line, austere dark. Not Windows 11 default chrome.
- Sample fixture should be a "good clean backtest" — well-known broker, decimal-dot locale, ~500 trades, smooth-ish equity curve. Demonstrates a good case before user sees real-world chaos.
- Onboarding flow should feel like setup for a precision instrument, not a SaaS sign-up. Each step explained briefly with the "why" — e.g., "We never auto-detect MT4 — you confirm so we never write to the wrong folder."
- The demo-broker designation step should display the cross-check sources Phalanx uses (`accounts.ini Server=`, `ACCOUNT_TRADE_MODE`, broker-name pattern) so the user understands why a "live-looking" account name might be rejected.
- The MetaEditor EULA review (COMPL-05) is a documented compliance task — the deliverable is a written analysis in `.planning/compliance/metaeditor-eula-review.md` (or similar) with sign-off date, even though no code is written.

</specifics>

<code_context>
## Existing Code Insights

### Reusable Assets

- **None yet** — Phase 0 is the greenfield scaffold. The single-file HTML React prototype is a *design + UX + brand reference* but not a foundation to copy code from. Treat it as documentation.

### Established Patterns

- **From PROJECT.md / research / CLAUDE.md (locked patterns to apply from day one):**
  - Cargo workspace with pure-domain crates (parser, mql4-gen, scoring, tournament, methodology, domain, repository) + thin Tauri service layer
  - Async via `tokio` throughout the service layer
  - `sqlx` migrations under `migrations/` (timestamped, forward-only) — first migration includes UUID PKs + `created_at` / `updated_at` / `deleted_at` on every table
  - `tracing` for logs, `Figment` for config, `tauri-specta` for typed IPC, `serde_norway` for YAML
  - Phalanx visual identity ported from prototype (Tailwind v4 + shadcn/ui owned primitives)

### Integration Points

- **MT4/Experts/** and **MT4/tester/files/** — the two filesystem boundaries Phalanx talks to. User confirms both during onboarding (FOUND-04 path-scope policy applies).
- **`%LOCALAPPDATA%/Phalanx/`** — primary storage for SQLite DB and config; refuse OneDrive/Dropbox-synced parents.
- **`%APPDATA%/Phalanx/logs/`** — daily-rotated tracing logs.
- **`templates/mql4/`** — Tera templates bundled in installer, loaded at startup.
- **`methodologies/`** — YAML registry directory bundled with starter set, validated against frozen JSON Schema.
- **`migrations/`** — sqlx-tracked schema migrations; migration 0001 establishes UUID + timestamp + soft-delete baseline.

</code_context>

<expert_review>
## Expert Roundtable Review

Skipped — user confident in decisions. The four areas were narrow implementation choices on a foundation already pressure-tested in the project-level roundtable during `/gsd:new-project`. Roundtable for Phase 0 would have re-debated already-locked architectural decisions.

</expert_review>

<deferred>
## Deferred Ideas

- **Multi-MT4-install profiles** (named profiles like 'IC Markets Demo', 'Pepperstone Backtest' switchable from a top-bar dropdown). v1 ships single primary MT4. Revisit in v1.x if user actually wants it.
- **System tray with quick actions / forward-test status indicator.** Worth reconsidering once forward-test poller is shipping in Phase 5 — if background polling makes a tray icon feel necessary.
- **Detached chart-compare window for multi-monitor.** Could be a small Phase 4 enhancement once the leaderboard + trader-compare flows exist.
- **User-editable templates in `%APPDATA%/Phalanx/templates/`** with override-fall-back-to-builtin lookup. Would unlock power-user customization but invites breakage. Phase 2/3 add-on if asked for.
- **Sample fixture gallery** (3–5 fixtures across broker locales) selectable during onboarding. Currently bundling one. If users frequently report "sample doesn't look like my broker," expand.
- **Auto-update wiring in Phase 0.** Currently planned as Phase 6 release work. Could move forward if useful for dogfooding.

</deferred>

---

*Phase: 00-foundation-compliance-gates*
*Context gathered: 2026-04-19*
