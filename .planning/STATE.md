# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-04-19)

**Core value:** The smoothest equity curve over 10+ years of real backtest data wins — enforced through real MT4 ingestion, mandatory out-of-sample validation, and a composite scoring formula that penalises chop, drawdown, and overfitting.
**Current focus:** Phase 0 — Foundation + Compliance Gates

## Current Position

Phase: 0 of 6 (Foundation + Compliance Gates)
Plan: 0 of TBD in current phase
Status: Ready to plan
Last activity: 2026-04-19 — Roadmap created (7 phases, 105 REQ-IDs mapped, 100% coverage)

Progress: [░░░░░░░░░░] 0%

## Performance Metrics

**Velocity:**
- Total plans completed: 0
- Average duration: — min
- Total execution time: 0.0 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| - | - | - | - |

**Recent Trend:**
- Last 5 plans: —
- Trend: — (no data yet)

*Updated after each plan completion*

## Accumulated Context

### Decisions

Decisions are logged in PROJECT.md Key Decisions table.
Recent decisions affecting current work:

- Roadmap: 7-phase vertical-slice structure (Phase 0 → Phase 6), derived from research SUMMARY.md and ARCHITECTURE.md vertical-slice ordering.
- Roadmap: methodology JSON Schema freezes at Phase 2 exit (architectural keystone consumed by generator + scorer + trader pool).
- Roadmap: MT4 parser must pass ≥5 broker fixtures (incl. EU decimal-comma + ≥1 non-Latin header) before Phase 1 closes — non-negotiable.
- Roadmap: look-ahead lint built **before** first generator template in Phase 3.
- Roadmap: walk-forward / OOS-degradation penalty + structural risk filter ship in v1 (Phase 2) — non-negotiable, retrofitting forces re-scoring history.
- Roadmap: demo-only enforcement is compile-time absent in v1 (no live code path exists), enforced in Phase 0 + audited in Phase 5.

### Pending Todos

None yet.

### Blockers/Concerns

- COMPL-05 (MetaEditor auto-compile EULA review) must complete in Phase 0 to unblock GEN-09 in Phase 3.
- Five-broker `.htm` fixture acquisition strategy not yet specified — Phase 1 hard gate; should be resolved during Phase 0 or Phase 1 prep.
- Tera vs askama template-engine decision is open — STACK.md prefers askama (compile-time), ARCHITECTURE.md prefers Tera (runtime-editable). Resolve in Phase 0.
- Non-US compliance posture (UK FCA, EU MiFID II, APAC ASIC/MAS) not researched — required before any non-US release; surface in Phase 6 sign-off.

## Session Continuity

Last session: 2026-04-19
Stopped at: Roadmap drafted and written to .planning/ROADMAP.md; STATE.md initialised; REQUIREMENTS.md traceability updated. Awaiting user approval before `/gsd:plan-phase 0`.
Resume file: None
