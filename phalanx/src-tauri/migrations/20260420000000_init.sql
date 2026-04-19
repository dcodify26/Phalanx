-- Phalanx initial schema (Plan 00-02 Task 2; FOUND-03).
-- Establishes the singleton app_settings row, the schema_versions log,
-- and the compliance_log table that every later phase writes into.
--
-- BASELINE INVARIANT for Phase 1+ migrations:
--   Every business-data table MUST carry:
--     id           TEXT PRIMARY KEY  (UUID v7, time-sortable)
--     created_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
--     updated_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
--   Soft-deletable tables additionally carry:
--     deleted_at   TEXT NULL
--   See the commented `backtest_runs` example at the bottom of this file
--   — reviewers reject any future migration that omits this shape.

PRAGMA foreign_keys = ON;

CREATE TABLE schema_versions (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
INSERT INTO schema_versions (version) VALUES (1);

-- Singleton row enforced by PK + CHECK (id = 1). All Plan 05 onboarding
-- mutations are UPDATE on id = 1 — never INSERT (RESEARCH Pitfall E).
CREATE TABLE app_settings (
    id                            INTEGER PRIMARY KEY CHECK (id = 1),
    -- Compliance gates (Plan 04)
    disclaimer_acknowledged_at    TEXT NULL,
    disclaimer_version            INTEGER NULL,
    -- Onboarding state machine (Plan 05)
    onboarding_step               TEXT NOT NULL DEFAULT 'disclaimer',
    -- Demo broker designation (Plan 05; full multi-source verify is Phase 5)
    demo_broker_account_id        TEXT NULL,
    demo_broker_server            TEXT NULL,
    demo_broker_designated_at     TEXT NULL,
    -- MT4 paths (set after assisted scan + user confirm in Plan 05)
    mt4_install_root              TEXT NULL,
    mt4_experts_dir               TEXT NULL,
    mt4_tester_files_dir          TEXT NULL,
    mt4_terminal_exe              TEXT NULL,
    mt4_build                     INTEGER NULL,
    -- Tickstory wizard stub (full wizard is Phase 5)
    tickdata_configured           INTEGER NOT NULL DEFAULT 0,
    -- Window state (tauri-plugin-window-state mirrors here for portability)
    window_position_x             INTEGER NULL,
    window_position_y             INTEGER NULL,
    window_width                  INTEGER NULL,
    window_height                 INTEGER NULL,
    -- Lifecycle timestamps (baseline shape; UPDATE triggers fire on app_settings too)
    created_at                    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at                    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
INSERT INTO app_settings (id) VALUES (1);

-- Compliance audit log — Plan 04 disclaimer ack, Plan 05 onboarding,
-- and Phase 5 forward-test demo verification all write to this table.
CREATE TABLE compliance_log (
    id          TEXT PRIMARY KEY,                                              -- UUID v7
    event_type  TEXT NOT NULL,                                                  -- e.g. 'disclaimer_ack'
    payload     TEXT NOT NULL,                                                  -- JSON
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
CREATE INDEX idx_compliance_log_event_type ON compliance_log(event_type, created_at);

-- ─────────────────────────────────────────────────────────────────────
-- BASELINE TABLE SHAPE — committed as a comment so reviewers can point
-- to it when rejecting any Phase 1+ migration that drops the invariant.
-- ─────────────────────────────────────────────────────────────────────
-- CREATE TABLE backtest_runs (
--     id              TEXT PRIMARY KEY,                                       -- UUID v7
--     methodology_id  TEXT NOT NULL,
--     trader_id       TEXT NOT NULL,
--     symbol          TEXT NOT NULL,
--     -- ... domain columns ...
--     created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
--     updated_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
--     deleted_at      TEXT NULL                                               -- soft-delete
-- );
