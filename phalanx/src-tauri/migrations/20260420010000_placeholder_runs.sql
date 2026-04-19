-- Phase-0-temporary placeholder. Phase 1 INGEST migrates and drops this table.
-- Owned by Plan 05 (00-05) — sample-fixture import in onboarding wizard.
-- Schema mirrors the FOUND-03 baseline (UUID v7 PK + created_at/updated_at/deleted_at).
--
-- The Phase 0 sample-fixture import flow writes ONE hardcoded row keyed by the
-- SHA-256 hash of the bundled .htm bytes so the user lands in a populated Lab
-- placeholder immediately. Phase 1 INGEST will:
--   1. Replace the hardcoded write with the real MT4 .htm parser invocation.
--   2. Add a forward-only migration that COPIES rows of interest into the real
--      backtest_runs table (whose schema is the BASELINE comment in 0001).
--   3. DROP this placeholder table in the same Phase 1 migration.
--
-- Because migrations are forward-only, this file MUST stay in the repo even
-- after Phase 1 ships — sqlx requires every migration to be re-applicable for
-- a fresh install.

CREATE TABLE placeholder_backtest_runs (
  id          TEXT PRIMARY KEY,                                                -- UUID v7 (time-sortable)
  source_hash TEXT NOT NULL,                                                   -- SHA-256 of the .htm bytes (lowercase hex)
  label       TEXT NOT NULL,                                                   -- human-readable label
  created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  deleted_at  TEXT NULL                                                        -- soft-delete column per FOUND-03 baseline
);

CREATE INDEX idx_placeholder_backtest_runs_source_hash
  ON placeholder_backtest_runs(source_hash);
