-- Phalanx Phase 1 — backtest_runs + optimization_runs (Plan 01-02 Task 1).
--
-- Forward-only migration. Replaces the Phase-0-temporary placeholder.
--
-- The Phase 0 placeholder migration file
-- (`20260420010000_placeholder_runs.sql`) STAYS in repo even after this
-- migration drops the table — sqlx requires every migration to be
-- re-applicable on a fresh install. This file is the cleanup + the real
-- shape; the placeholder migration is the "create then drop" prelude
-- that any fresh DB still replays in timestamp order.
--
-- Schema mirrors RESEARCH §13 verbatim. Decimal-precision columns are
-- stored as TEXT (rust_decimal serialises via the workspace `serde-str`
-- feature; SQLite would otherwise lose precision via REAL). Trade list
-- and equity curve are persisted as JSON in their own columns to keep
-- Phase 1's repository simple. Phase 2's scoring engine reads them back
-- and computes derived metrics; Phase 4 may decide to normalise into
-- separate trade_log / equity_points tables once query patterns settle.
--
-- Per RESEARCH §"Open Questions" #2: this migration does NOT data-copy
-- placeholder rows into backtest_runs. Users re-import the sample
-- fixture through Phase 1's new ingest pipeline.

-- ── Phase 0 placeholder cleanup ─────────────────────────────────────
DROP INDEX IF EXISTS idx_placeholder_backtest_runs_source_hash;
DROP TABLE IF EXISTS placeholder_backtest_runs;

-- ── Single-run backtests ────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS backtest_runs (
    id                    TEXT PRIMARY KEY,                          -- UUID v7 (time-sortable)
    source_hash           TEXT NOT NULL UNIQUE,                      -- SHA-256 hex of the raw .htm bytes
    source_path           TEXT NOT NULL,                             -- absolute path of the imported file
    -- Provenance + meta
    encoding              TEXT NOT NULL,                             -- e.g. 'utf-8', 'windows-1252', 'windows-1251'
    locale                TEXT NOT NULL CHECK (locale IN ('dot','comma')),
    mt4_build             INTEGER NULL,
    broker_label          TEXT NOT NULL,                             -- e.g. 'IC Markets-Demo (Build 1380)' raw broker line
    -- Symbol / period
    symbol                TEXT NOT NULL,                             -- 'XAUUSD'
    period_label          TEXT NOT NULL,                             -- '1 Hour (H1)' style raw label
    period_start          TEXT NOT NULL,                             -- ISO-8601
    period_end            TEXT NOT NULL,                             -- ISO-8601
    -- Modelling quality (FOUND-03 baseline ID + INGEST-10 floor surfacing)
    modelling_quality_pct REAL NOT NULL,                             -- 0.00–100.00
    -- Summary metrics (rust_decimal serialised as TEXT)
    initial_deposit       TEXT NOT NULL,
    total_net_profit      TEXT NOT NULL,
    gross_profit          TEXT NOT NULL,
    gross_loss            TEXT NOT NULL,                             -- negative
    profit_factor         TEXT NULL,                                 -- NULL if MT4 reported "—"
    expected_payoff       TEXT NULL,
    absolute_drawdown     TEXT NOT NULL,
    maximal_drawdown_abs  TEXT NOT NULL,
    maximal_drawdown_pct  REAL NOT NULL,
    relative_drawdown_pct REAL NOT NULL,
    relative_drawdown_abs TEXT NOT NULL,
    sharpe_ratio          TEXT NULL,                                 -- some brokers don't include it
    total_trades          INTEGER NOT NULL,
    spread_label          TEXT NOT NULL,                             -- 'Current (20)' raw
    -- Bulk JSON columns (kept as JSON in v1; can normalise later)
    trades_json           TEXT NOT NULL,                             -- Trade[] serialised
    equity_points_json    TEXT NOT NULL,                             -- EquityPoint[] serialised
    -- Lifecycle (FOUND-03 baseline)
    created_at            TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at            TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    deleted_at            TEXT NULL
);
CREATE INDEX IF NOT EXISTS idx_backtest_runs_source_hash ON backtest_runs(source_hash);
CREATE INDEX IF NOT EXISTS idx_backtest_runs_symbol      ON backtest_runs(symbol);
CREATE INDEX IF NOT EXISTS idx_backtest_runs_created_at  ON backtest_runs(created_at);

-- ── Optimization runs (INGEST-07) ───────────────────────────────────
-- Phase 1 detects + stores them differently. Phase 2/4 surfaces the
-- parameter table. Schema captures: source provenance + N parameter
-- sets as JSON.
CREATE TABLE IF NOT EXISTS optimization_runs (
    id                  TEXT PRIMARY KEY,
    source_hash         TEXT NOT NULL UNIQUE,
    source_path         TEXT NOT NULL,
    encoding            TEXT NOT NULL,
    locale              TEXT NOT NULL CHECK (locale IN ('dot','comma')),
    mt4_build           INTEGER NULL,
    broker_label        TEXT NOT NULL,
    symbol              TEXT NOT NULL,
    period_label        TEXT NOT NULL,
    period_start        TEXT NOT NULL,
    period_end          TEXT NOT NULL,
    parameter_set_count INTEGER NOT NULL,
    parameter_sets_json TEXT NOT NULL,                               -- ParameterSet[] serialised
    created_at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    deleted_at          TEXT NULL
);
CREATE INDEX IF NOT EXISTS idx_optimization_runs_source_hash ON optimization_runs(source_hash);
CREATE INDEX IF NOT EXISTS idx_optimization_runs_symbol      ON optimization_runs(symbol);

-- ── schema_versions tracking ────────────────────────────────────────
INSERT INTO schema_versions (version) VALUES (2);
