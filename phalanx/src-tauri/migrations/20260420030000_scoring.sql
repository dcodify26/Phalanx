-- Phalanx Phase 2 Plan 02-02 — scoring outcomes.
-- Forward-only migration. Records every score computed for any backtest run.
-- ScoreBreakdown JSON column lets the UI render the full breakdown without
-- recomputing; the numeric summary columns let the leaderboard sort by score
-- without parsing JSON.
--
-- This file is sibling to 20260420030001_tournament.sql (Plan 02-03) which
-- appends tournament_seasons, season_transitions, and audit_log. Both
-- replayed in order on fresh install; AppState construction expects both.

CREATE TABLE IF NOT EXISTS scores (
    id                       TEXT PRIMARY KEY,                                              -- UUID v7
    backtest_run_id          TEXT NOT NULL,                                                 -- FK to backtest_runs.id (logical; soft-delete elsewhere)
    formula_version          INTEGER NOT NULL,                                              -- SCORING_FORMULA_VERSION at compute time
    mode                     TEXT NOT NULL CHECK (mode IN ('lab','tournament')),
    outcome                  TEXT NOT NULL CHECK (outcome IN ('scored','rejected_structural','rejected_trade_count')),
    is_score                 REAL NULL,                                                     -- NULL on rejection
    final_score              REAL NULL,                                                     -- NULL on rejection
    breakdown_json           TEXT NOT NULL,                                                 -- ScoreBreakdown serialized; OR rejection details
    structural_filter_passed INTEGER NULL,                                                  -- 0/1; NULL when filter not run
    created_at               TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at               TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    deleted_at               TEXT NULL,
    UNIQUE (backtest_run_id, formula_version)                                               -- one score per (run, formula version) pair
);

CREATE INDEX IF NOT EXISTS idx_scores_backtest_run_id ON scores(backtest_run_id);
CREATE INDEX IF NOT EXISTS idx_scores_final_score     ON scores(final_score DESC);         -- leaderboard sort
CREATE INDEX IF NOT EXISTS idx_scores_created_at      ON scores(created_at);

-- schema_versions tracking
INSERT INTO schema_versions (version) VALUES (3);
