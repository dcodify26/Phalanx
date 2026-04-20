-- Phalanx Phase 2 Plan 02-03 — tournament tables.
-- Forward-only. Builds the season state machine + audit infrastructure.
-- Event-sourced: tournament_seasons holds the season metadata; season_transitions
-- is the append-only event log (current state derived by fold per RESEARCH §5.1).
-- audit_log captures every gate decision + every state transition + every
-- top-3 selection so TOURN-10 is a single mechanism — no separate "audit hooks".
--
-- Note: Plan 02-02 ships 20260420030000_scoring.sql (schema_versions version 3)
-- in the same wave. Both apply in lexicographic order on a fresh install.
-- This file is the SECOND of the pair (version 4).

CREATE TABLE IF NOT EXISTS tournament_seasons (
    id                          TEXT PRIMARY KEY,                                              -- UUID v7
    name                        TEXT NOT NULL,
    locked_symbols_json         TEXT NOT NULL,                                                 -- Vec<String> of MT4 symbols
    is_window_start             TEXT NOT NULL,                                                 -- ISO-8601
    is_window_end               TEXT NOT NULL,
    oos_window_start            TEXT NOT NULL,
    oos_window_end              TEXT NOT NULL,
    wfo_train_months            INTEGER NOT NULL DEFAULT 12,
    wfo_test_months             INTEGER NOT NULL DEFAULT 3,
    wfo_step_months             INTEGER NOT NULL DEFAULT 3,
    free_parameter_cap          INTEGER NOT NULL DEFAULT 5,
    modelling_quality_floor_pct REAL    NOT NULL DEFAULT 90.0,
    scoring_formula_version     INTEGER NOT NULL,                                              -- locked at season creation per SCORE-06
    created_at                  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at                  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    deleted_at                  TEXT NULL
);
CREATE INDEX IF NOT EXISTS idx_tournament_seasons_created_at ON tournament_seasons(created_at);

CREATE TABLE IF NOT EXISTS season_transitions (
    id              TEXT PRIMARY KEY,
    season_id       TEXT NOT NULL,                                                             -- FK to tournament_seasons.id (logical; no FK constraint for append performance)
    at              TEXT NOT NULL,                                                             -- ISO-8601
    from_phase      TEXT NOT NULL CHECK (from_phase IN ('submissions','backtesting','judging','top_3_selection','forward_test','settlement')),
    to_phase        TEXT NOT NULL CHECK (to_phase   IN ('submissions','backtesting','judging','top_3_selection','forward_test','settlement')),
    intent          TEXT NOT NULL,                                                             -- AdvanceIntent variant snake_case
    actor           TEXT NOT NULL,                                                             -- 'user' | 'system'
    notes           TEXT NULL,
    formula_version INTEGER NOT NULL,
    created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
CREATE INDEX IF NOT EXISTS idx_season_transitions_season_id ON season_transitions(season_id);
CREATE INDEX IF NOT EXISTS idx_season_transitions_at        ON season_transitions(at);

CREATE TABLE IF NOT EXISTS audit_log (
    id              TEXT PRIMARY KEY,
    at              TEXT NOT NULL,
    actor           TEXT NOT NULL,
    formula_version INTEGER NOT NULL,
    kind            TEXT NOT NULL,                                                             -- AuditEventKind tag (snake_case); no CHECK so new variants in Phase 5 don't require a migration
    detail_json     TEXT NOT NULL,                                                             -- AuditEventKind payload as JSON
    created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
CREATE INDEX IF NOT EXISTS idx_audit_log_at   ON audit_log(at);
CREATE INDEX IF NOT EXISTS idx_audit_log_kind ON audit_log(kind);

INSERT INTO schema_versions (version) VALUES (4);
