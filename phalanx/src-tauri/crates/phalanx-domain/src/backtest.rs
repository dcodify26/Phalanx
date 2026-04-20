//! Shared backtest-domain types.
//!
//! These types are the contract between `phalanx-mt4-parser` (which
//! produces them from broker `.htm` reports), `phalanx-repository` (which
//! persists them as columns + JSON blobs in `backtest_runs` /
//! `optimization_runs`), and the Tauri host's IPC layer (which surfaces
//! them in TypeScript via `tauri-specta`).
//!
//! Plan 01-01 ships the types; Plan 01-02 wires the repository; Plan
//! 01-03 wires the IPC commands. `specta::Type` derives are baked in
//! up-front so Plan 01-03 doesn't have to retroactively decorate.
//!
//! Decimal serialisation: rust_decimal's `serde-str` workspace feature
//! flips the default impl to (de)serialise as a string literal. That
//! keeps the JSON wire-format precise (no f64 round-tripping) AND
//! makes `Option<Decimal>` work transparently with `null` — no
//! per-field `#[serde(with = ...)]` needed.

use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// ─── Locale ─────────────────────────────────────────────────────────
//
// Decimal-comma (EU) vs decimal-dot (US/UK/Asia mostly) — detected at
// parse time from the numeric-cell pattern, NOT the header language
// (per RESEARCH §"Pitfall 1").

/// Decimal punctuation locale of an MT4 broker report.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type,
)]
#[serde(rename_all = "snake_case")]
pub enum Locale {
    /// `1,234.56` — dot as decimal separator (US, UK, Australia, most of Asia).
    Dot,
    /// `1.234,56` — comma as decimal separator (EU continent, parts of LATAM).
    Comma,
}

// ─── Broker label + MT4 build ───────────────────────────────────────

/// Verbatim broker line as it appears in the report header.
///
/// Phase 1 stores the raw string. Later phases may add structured
/// parsing (broker name, build, account flavour) but the source-of-
/// truth is the original text — never reformatted.
#[derive(
    Debug, Default, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type,
)]
#[serde(deny_unknown_fields)]
pub struct BrokerLabel {
    pub raw: String,
}

/// MT4 terminal build version, when the parser can find it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Mt4Build {
    Known { build: u32 },
    Unknown,
}

// ─── Summary metrics (the top header table of the .htm report) ──────

/// Summary metrics extracted from the top header table of an MT4
/// Strategy Tester report (INGEST-03).
///
/// Decimal fields are exact; floating-point fields are limited to
/// percentage values that MT4 itself formats as `NN.NN%` (no need for
/// Decimal precision) or to `modelling_quality_pct` (the INGEST-10 gate
/// surfaces this prominently in Lab and uses it to badge below-floor
/// reports as Lab-only).
///
/// `profit_factor`, `expected_payoff`, and `sharpe_ratio` are `Option`
/// because some MT4 builds emit `—` / `-` / blank when the value is
/// not computable (e.g. profit_factor with zero gross_loss). Per the
/// "fail loud, never silently corrupt" doctrine, we surface absence as
/// `None` rather than guessing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct SummaryMetrics {
    pub initial_deposit: Decimal,
    pub total_net_profit: Decimal,
    pub gross_profit: Decimal,
    pub gross_loss: Decimal,
    pub profit_factor: Option<Decimal>,
    pub expected_payoff: Option<Decimal>,
    pub absolute_drawdown: Decimal,
    pub maximal_drawdown_abs: Decimal,
    pub maximal_drawdown_pct: f64,
    pub relative_drawdown_pct: f64,
    pub relative_drawdown_abs: Decimal,
    pub sharpe_ratio: Option<Decimal>,
    pub total_trades: u32,
    pub modelling_quality_pct: f64,
    pub symbol: String,
    pub period_label: String,
    pub period_start: NaiveDateTime,
    pub period_end: NaiveDateTime,
    pub spread_label: String,
}

// ─── Trades ─────────────────────────────────────────────────────────

/// Operation kind from the MT4 trade table.
///
/// MT4 emits one row per *operation*, not per *round-trip trade*. A
/// closed long position is two rows: a `Buy` (the open) and a
/// `TakeProfit` / `StopLoss` / `Close` (the close). The `Order` column
/// is what pairs them.
///
/// `BalanceEvent`-shaped operations (`Deposit`, `Withdrawal`) are
/// account-level — they have no matching open row.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", content = "label", rename_all = "snake_case")]
pub enum TradeKind {
    Buy,
    Sell,
    BuyLimit,
    SellLimit,
    BuyStop,
    SellStop,
    ModifyTp,
    ModifySl,
    TakeProfit,
    StopLoss,
    Close,
    Deposit,
    Withdrawal,
    /// Anything else (e.g. partial closes, broker-specific labels).
    /// The original cell text is preserved verbatim.
    Other(String),
}

/// One row from the MT4 trade table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    pub time: NaiveDateTime,
    pub kind: TradeKind,
    pub order: u32,
    pub size: Decimal,
    pub price: Decimal,
    pub sl: Option<Decimal>,
    pub tp: Option<Decimal>,
    pub profit: Option<Decimal>,
    pub balance_after: Option<Decimal>,
}

/// A trade as the parser exposes it to downstream consumers.
///
/// `RoundTrip` is the common case (one open + one close paired by
/// `Order`); `OpenAtEnd` covers positions still open when the test
/// ended; `BalanceEvent` covers account credits/debits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Trade {
    RoundTrip {
        open: Operation,
        close: Operation,
    },
    OpenAtEnd {
        open: Operation,
    },
    BalanceEvent {
        time: NaiveDateTime,
        kind: TradeKind,
        amount: Decimal,
    },
}

// ─── Equity curve points ────────────────────────────────────────────

/// What kind of balance reading this point represents.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type,
)]
#[serde(rename_all = "snake_case")]
pub enum EquityPointKind {
    /// The account state at the start of the test (one per report).
    Initial,
    /// Balance immediately before applying a closed trade's profit.
    PreTrade,
    /// Balance immediately after applying a closed trade's profit.
    PostTrade,
}

/// One sample on the reconstructed equity curve (INGEST-05).
///
/// We reconstruct from the trade list rather than trusting the GIF
/// chart's resolution — Lightweight Charts will render whatever density
/// we feed it, and the full per-trade resolution is what downstream
/// scoring (Phase 2) wants for drawdown / Ulcer / monthly-consistency.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(deny_unknown_fields)]
pub struct EquityPoint {
    pub time: NaiveDateTime,
    pub balance: Decimal,
    pub kind: EquityPointKind,
}

// ─── Backtest report (aggregate) ────────────────────────────────────

/// A complete backtest report as consumed by the scoring engine.
///
/// This type aggregates the individual domain types into a single value
/// that `phalanx-scoring` (Phase 2) can operate on without depending on
/// `phalanx-mt4-parser`. The Tauri host's `services::scoring` module
/// reconstructs this from the `backtest_runs` DB row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BacktestReport {
    pub source_path: String,
    pub source_hash: String,
    pub encoding: String,
    pub locale: Locale,
    pub mt4_build: Mt4Build,
    pub broker_label: BrokerLabel,
    pub summary: SummaryMetrics,
    pub trades: Vec<Trade>,
    pub equity_points: Vec<EquityPoint>,
}

// ─── Tests ──────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn ts(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").unwrap()
    }

    #[test]
    fn locale_serializes_snake_case() {
        let dot = serde_json::to_string(&Locale::Dot).unwrap();
        assert_eq!(dot, "\"dot\"");
        let comma = serde_json::to_string(&Locale::Comma).unwrap();
        assert_eq!(comma, "\"comma\"");
    }

    #[test]
    fn summary_metrics_round_trips_via_serde_json() {
        let original = SummaryMetrics {
            initial_deposit: Decimal::from_str("10000.00").unwrap(),
            total_net_profit: Decimal::from_str("3142.55").unwrap(),
            gross_profit: Decimal::from_str("9876.40").unwrap(),
            gross_loss: Decimal::from_str("-6733.85").unwrap(),
            profit_factor: Some(Decimal::from_str("1.47").unwrap()),
            expected_payoff: Some(Decimal::from_str("15.71").unwrap()),
            absolute_drawdown: Decimal::from_str("412.30").unwrap(),
            maximal_drawdown_abs: Decimal::from_str("1247.85").unwrap(),
            maximal_drawdown_pct: 10.42,
            relative_drawdown_pct: 10.42,
            relative_drawdown_abs: Decimal::from_str("1247.85").unwrap(),
            sharpe_ratio: None,
            total_trades: 200,
            modelling_quality_pct: 99.90,
            symbol: "XAUUSD".into(),
            period_label: "1 Hour (H1)".into(),
            period_start: ts("2024-01-01T00:00:00"),
            period_end: ts("2024-12-31T23:59:00"),
            spread_label: "Current (20)".into(),
        };
        let json = serde_json::to_string(&original).unwrap();
        let parsed: SummaryMetrics = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, original);
        // Sharpe absence round-trips as null.
        assert!(parsed.sharpe_ratio.is_none());
    }

    #[test]
    fn trade_round_trip_serializes_with_tag() {
        let open = Operation {
            time: ts("2024-01-02T09:00:00"),
            kind: TradeKind::Buy,
            order: 1,
            size: Decimal::from_str("0.10").unwrap(),
            price: Decimal::from_str("2071.45").unwrap(),
            sl: Some(Decimal::from_str("2061.45").unwrap()),
            tp: Some(Decimal::from_str("2086.45").unwrap()),
            profit: None,
            balance_after: None,
        };
        let close = Operation {
            time: ts("2024-01-02T14:00:00"),
            kind: TradeKind::TakeProfit,
            order: 1,
            size: Decimal::from_str("0.10").unwrap(),
            price: Decimal::from_str("2086.45").unwrap(),
            sl: Some(Decimal::from_str("2061.45").unwrap()),
            tp: Some(Decimal::from_str("2086.45").unwrap()),
            profit: Some(Decimal::from_str("150.00").unwrap()),
            balance_after: Some(Decimal::from_str("10150.00").unwrap()),
        };
        let trade = Trade::RoundTrip {
            open: open.clone(),
            close: close.clone(),
        };
        let json = serde_json::to_string(&trade).unwrap();
        assert!(json.contains("\"type\":\"round_trip\""));
        let parsed: Trade = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, trade);
    }

    #[test]
    fn equity_point_kinds_round_trip() {
        let p = EquityPoint {
            time: ts("2024-01-01T00:00:00"),
            balance: Decimal::from_str("10000.00").unwrap(),
            kind: EquityPointKind::Initial,
        };
        let json = serde_json::to_string(&p).unwrap();
        assert!(json.contains("\"kind\":\"initial\""));
        let parsed: EquityPoint = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, p);
    }

    #[test]
    fn mt4_build_known_and_unknown_round_trip() {
        let known = Mt4Build::Known { build: 1380 };
        let json = serde_json::to_string(&known).unwrap();
        assert!(json.contains("\"kind\":\"known\""));
        let parsed: Mt4Build = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, known);

        let unknown = Mt4Build::Unknown;
        let json = serde_json::to_string(&unknown).unwrap();
        assert!(json.contains("\"kind\":\"unknown\""));
        let parsed: Mt4Build = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, unknown);
    }

    #[test]
    fn broker_label_default_empty() {
        let bl = BrokerLabel::default();
        assert!(bl.raw.is_empty());
    }

    #[test]
    fn decimal_serializes_as_string_under_serde_str() {
        // Sanity check: confirm rust_decimal's serde-str feature is on
        // (Plan 01-01 contract — JSON precision + null-aware Option).
        let d = Decimal::from_str("3142.55").unwrap();
        let json = serde_json::to_string(&d).unwrap();
        assert_eq!(json, "\"3142.55\"");
    }
}
