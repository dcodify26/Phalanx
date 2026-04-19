# Phalanx

## Project Brief

Phalanx is a local-first Tauri desktop application that runs a continuous tournament between **the Phalanx 100** — an elite roster of trading personas selected from a much larger procedural candidate pool by a qualifier tournament. Each of the 100 produces MT4 Expert Advisors scored on real MT4 Strategy Tester backtests over 10+ years of tick data. The top 3 strategies each season graduate to forward-testing on a demo broker account. The roster itself is a meta-tournament: candidates must pass the full Tournament-mode discipline (IS+OOS, modelling quality ≥ 90%, structural risk filter, OOS-degradation penalty) before earning a slot. Built as a single-user power tool for a serious retail trader who wants to discover disciplined, smooth-equity strategies through mass iteration rather than hand-crafting one EA at a time.

**Core value:** The smoothest equity curve over 10+ years of real backtest data wins — enforced through real MT4 ingestion, mandatory out-of-sample validation, and a composite scoring formula that penalises chop, drawdown, and overfitting.

## Current Phase

Phase 0: Foundation + Compliance Gates — Tauri/Rust/SQLite scaffold, frozen methodology JSON Schema, disclaimer + demo-only gates, onboarding wizard, test infrastructure.
Status: Ready to plan.

## Technology Stack

- **Desktop shell:** Tauri 2.10+ (Rust core + WebView2 frontend; ~8MB bundle vs Electron's 120MB+)
- **Frontend:** React 19 + Vite 7 + TypeScript 5.7 strict (`noUncheckedIndexedAccess`); Tailwind v4 + shadcn/ui (owned primitives required by locked brand identity); Zustand 5 + TanStack Query 5
- **Charting:** Lightweight Charts 5 (TradingView, ~45KB canvas) for equity curves; Recharts 2 for leaderboard sparklines
- **Rust backend (Tauri core):** Cargo workspace of pure-domain crates — `phalanx-mt4-parser`, `phalanx-mql4-gen`, `phalanx-scoring`, `phalanx-tournament`, `phalanx-methodology`, `phalanx-domain`, `phalanx-repository` — wrapped by a thin Tauri service layer. Async via `tokio`. Logging via `tracing`. Config via `Figment` (TOML + env).
- **Storage:** SQLite via `sqlx` (timestamped migrations, UUID PKs, `created_at`/`updated_at`/`deleted_at` from migration 0001 for v2 sync-readiness); `tauri-plugin-sql 2.4.0` for direct JS reads
- **Parsing & codegen:** `scraper 0.20` + `encoding_rs` + `rust_decimal 1.36` for MT4 `.htm` parsing; `serde_norway 0.9` for methodology YAML (NOT deprecated `serde_yaml` or unsound `serde_yml` per RUSTSEC-2025-0068); template engine TBD in Phase 0 (askama vs Tera)
- **IPC:** `tauri-specta` for typed Rust↔TypeScript commands
- **Testing:** `cargo nextest`, `proptest` (property-based), `insta` (snapshot), `cargo deny`; frontend Vitest + Playwright

## Current Objectives & Constraints

**Top objectives (v1):**
- MT4 backtest ingestion pipeline that survives broker-locale chaos (≥5 broker fixtures, EU + US + non-Latin)
- Methodology registry as versioned YAML — schema frozen at end of Phase 2 before MQL4 generator begins
- Composite scoring with mandatory walk-forward / OOS-degradation penalty + structural risk filter that runs **before** scoring
- MQL4 EA generator with look-ahead lint built **before** the first template ships
- Tournament engine with Lab vs Tournament mode separation
- Forward-test on demo broker only — code path for live trading literally does not exist in v1
- Hall of Fame "inspired-by" personas with public-source citations, no fabricated quotes

**Constraints:**
- **Tech stack locked:** Tauri 2 (Rust + React/Vite). Electron disqualified by bundle size and orchestration cost.
- **Storage locked:** SQLite local + UUID PKs + timestamps (sync-ready foundation, no sync engine in v1).
- **Methodology registry as the API contract:** Schema freeze before generator phase begins; changing schema later forces rewrite of generator + scorer.
- **Demo-only enforcement:** Multi-source verification (`accounts.ini` + `ACCOUNT_TRADE_MODE` + broker-name dictionary), default deny, re-verify every poll. Live trading code path absent at compile time, not config-disabled.
- **Brand locked:** Phalanx visual identity — serif-italic display, gold accents, austere dark palette, military-formation logo. Subtitle: "Hold the line. Top 3 take the book." No relitigation.
- **Smooth-curve thesis is exploitable** — martingale/grid have smoothest curves until they don't. Structural risk filter runs **before** scoring, not just inside metrics.
- **Vertical slices, not horizontal layers** — every phase from Phase 1 onward ships an end-to-end demoable artefact.

## Open Questions & Decisions

- [ ] **askama vs Tera template engine** — STACK.md prefers compile-time askama; ARCHITECTURE.md prefers runtime-editable Tera. Resolve in Phase 0.
- [ ] **MetaEditor `metaeditor.exe /compile` EULA review** — required before GEN-09 ships. Phase 0 deliverable.
- [ ] **Non-US jurisdiction compliance** — UK FCA / EU MiFID II / APAC ASIC + MAS not surveyed in research. Required before any public release outside US.
- [ ] **Tauri 2 compatibility verification triad** — `tauri-specta` API stability, `sqlx` vs `tauri-plugin-sql` interaction (avoid double-linking libsqlite3), Tauri 2 dynamic FS scope extension API. Phase 0 verifications.
- [ ] **Broker fixture acquisition strategy** — ≥5 broker `.htm` fixtures (EU decimal-comma + US dot + Asia non-Latin) is Phase 1 hard exit gate; sourcing plan TBD.
- [ ] **Hall of Fame attribution model** — opt-in vs opt-out, takedown protocol SLA, per-persona Compliance + Legal sign-off process. Phase 5 deliverable.
- [ ] **Methodology YAML schema versioning** — `schema_version` from migration 0001 is committed, but the deterministic forward-migration mechanism needs design before Phase 2 schema freeze.

## Role Invocation Guide

When working on this project, invoke the relevant expert roles from `~/.claude/skills/team/`:

**Foundation, scoring, parser (Phase 0–2):** Trading Systems Engineer (`d5`), Chief Architect (`d1`), Backend Architect (`d4`), Database Architect (`d4`), Data Engineer (`d5`), Domain Knowledge Curator (`d5`), Portfolio Strategist (`d18`), Equity & Stock Analyst (`d18`).

**MQL4 generator + batch orchestration (Phase 3–4):** Trading Systems Engineer, Domain Knowledge Curator, Backend Architect, Cloud & DevOps Engineer (`d4`), Senior Frontend Engineer (`d3`).

**UI port + visual identity (Phase 4):** Frontend Architect (`d3`), Lead UI/UX Designer (`d2`), Visual & Brand Designer (`d2`), Design Systems Engineer (`d2`), Accessibility Specialist (`d2`), Motion & Interaction Designer (`d2`).

**Forward-test + Hall of Fame (Phase 5):** Trading Systems Engineer, Compliance & Legal Specialist (`d7`), Security Engineer (`d7`), QA Engineer (`d7`), Behavioural Economist (`d19`).

**Release (Phase 6):** Cloud & DevOps Engineer, Security Engineer, Compliance & Legal Specialist, QA Engineer, Accessibility Specialist, Technical Writer (`d7`).

Each role applies their **Knowledge Update Protocol** before contributing, ensuring output reflects the current state of the art.

All roles operate to the **Top 1% Standard**: if the output would not be recognised as exceptional by the best practitioners in the world, it is not finished.

**Non-negotiable standards:** Security Engineer reviews every PLAN.md before execution. Accessibility Specialist reviews every UI task. No release without QA + Security + Compliance sign-off. Every decision traces to user value.

## Planning

- Project: `.planning/PROJECT.md`
- Requirements: `.planning/REQUIREMENTS.md` (110 v1 REQ-IDs across 14 categories — POOL grew 5→9 for the Phalanx 100 elite-roster + qualifier-tournament model)
- Roadmap: `.planning/ROADMAP.md` (7 phases)
- State: `.planning/STATE.md`
- Research: `.planning/research/` (STACK.md, FEATURES.md, ARCHITECTURE.md, PITFALLS.md, SUMMARY.md)
- Expert panel: `.planning/EXPERT-PANEL.md` (created by `/gsd:bind-experts`)

## Repository

- Remote: https://github.com/dcodify26/Phalanx
- Local prototype reference: the original single-file HTML React prototype is the design + UX + brand source of truth for the v1 rebuild. Treat it as a reference document, not a foundation to build on.
