//! Trade table extraction + count validation (INGEST-04, INGEST-06).
//!
//! Two-row pattern: each closed round-trip is one open row + one close
//! row paired by the `Order` column. Open-only orders at end-of-test
//! become `Trade::OpenAtEnd`. Account-level operations (`Deposit`,
//! `Withdrawal`) become `Trade::BalanceEvent`.
//!
//! Column lookup is by `<th>` header text, lowercased + matched against
//! a small dictionary that includes Cyrillic variants (Exness fixture
//! gate). NEVER positional indices for column kinds — brokers reorder
//! columns and we'd silently mis-attribute fields.
//!
//! Trade-count validation (INGEST-06) is a HARD `Err` — never a
//! warning. If header.total_trades doesn't match the number of round-
//! trips we found, the import fails with the explicit
//! expected-vs-found counts so the user knows exactly what broke.

use crate::error::ParserError;
use crate::locale::{parse_decimal, parse_decimal_optional};
use chrono::NaiveDateTime;
use phalanx_domain::{Locale, Operation, SummaryMetrics, Trade, TradeKind};
use rust_decimal::Decimal;
use scraper::{ElementRef, Html, Selector};
use std::collections::HashMap;

/// Canonical column kinds in an MT4 trade table. Order is irrelevant
/// — `detect_columns` builds a lookup map keyed by these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColumnKind {
    Idx,
    Time,
    Type,
    Order,
    Size,
    Price,
    Sl,
    Tp,
    Profit,
    Balance,
}

/// Map a lowercased header label to a `ColumnKind`. Returns `None` for
/// unknown labels (caller silently ignores them).
///
/// Cyrillic variants are baked in for the Exness fixture gate
/// (RESEARCH §"non-Latin column headers"). Adding more languages is a
/// matter of extending this match.
fn classify_label(raw: &str) -> Option<ColumnKind> {
    let s = raw.trim().to_lowercase();
    match s.as_str() {
        "#" | "no." | "no" | "№" => Some(ColumnKind::Idx),
        "time" | "время" => Some(ColumnKind::Time),
        "type" | "тип" => Some(ColumnKind::Type),
        "order" | "ордер" => Some(ColumnKind::Order),
        "size" | "lots" | "lot" | "объем" | "объём" => Some(ColumnKind::Size),
        "price" | "цена" => Some(ColumnKind::Price),
        "s/l" | "stop loss" | "stoploss" => Some(ColumnKind::Sl),
        "t/p" | "take profit" | "takeprofit" => Some(ColumnKind::Tp),
        "profit" | "прибыль" => Some(ColumnKind::Profit),
        "balance" | "баланс" => Some(ColumnKind::Balance),
        _ => None,
    }
}

/// Build a `ColumnKind -> column_index` map from a `<thead>` (or
/// header-shaped first `<tr>`) row.
pub fn detect_columns(
    header_row: &ElementRef<'_>,
) -> Result<HashMap<ColumnKind, usize>, ParserError> {
    let th_sel = Selector::parse("th").expect("static selector parses");
    let td_sel = Selector::parse("td").expect("static selector parses");
    let mut map = HashMap::new();
    let cells: Vec<String> = header_row
        .select(&th_sel)
        .map(|e| e.text().collect::<String>())
        .collect();
    let cells = if cells.is_empty() {
        header_row
            .select(&td_sel)
            .map(|e| e.text().collect::<String>())
            .collect()
    } else {
        cells
    };
    for (idx, raw) in cells.iter().enumerate() {
        if let Some(kind) = classify_label(raw) {
            map.entry(kind).or_insert(idx);
        }
    }
    if !map.contains_key(&ColumnKind::Time) || !map.contains_key(&ColumnKind::Order) {
        return Err(ParserError::TradeRowParse {
            row: 0,
            reason: format!(
                "trade-table header missing required columns (time/order); got labels: {cells:?}"
            ),
        });
    }
    Ok(map)
}

/// Locate the trade table among all `<table>` elements in the DOM.
///
/// Heuristic: walk every table; return the first one whose first row
/// (thead OR plain tr) classifies into `time` + `order` columns.
fn find_trade_table(dom: &Html) -> Option<(ElementRef<'_>, HashMap<ColumnKind, usize>)> {
    let table_sel = Selector::parse("table").ok()?;
    let row_sel = Selector::parse("tr").ok()?;
    for table in dom.select(&table_sel) {
        // Prefer thead row if present, else first tr.
        let mut rows = table.select(&row_sel);
        let first = rows.next()?;
        if let Ok(map) = detect_columns(&first) {
            return Some((table, map));
        }
    }
    None
}

/// Map a raw `Type` column value to a `TradeKind`. Falls back to
/// `Other(raw)` so we don't lose information.
fn classify_kind(raw: &str) -> TradeKind {
    let s = raw.trim().to_lowercase();
    match s.as_str() {
        "buy" => TradeKind::Buy,
        "sell" => TradeKind::Sell,
        "buy limit" | "buy_limit" | "buylimit" => TradeKind::BuyLimit,
        "sell limit" | "sell_limit" | "selllimit" => TradeKind::SellLimit,
        "buy stop" | "buy_stop" | "buystop" => TradeKind::BuyStop,
        "sell stop" | "sell_stop" | "sellstop" => TradeKind::SellStop,
        "modify" | "t/p" => TradeKind::ModifyTp,
        "s/l" => TradeKind::ModifySl,
        "take profit" | "t / p" | "tp" => TradeKind::TakeProfit,
        "stop loss" | "s / l" | "sl" => TradeKind::StopLoss,
        "close" | "close at stop" => TradeKind::Close,
        "deposit" => TradeKind::Deposit,
        "withdrawal" => TradeKind::Withdrawal,
        _ => TradeKind::Other(raw.trim().to_string()),
    }
}

/// Is this kind a balance-event (account credit/debit, no matching
/// open row)?
fn is_balance_event(k: &TradeKind) -> bool {
    matches!(k, TradeKind::Deposit | TradeKind::Withdrawal)
}

/// Is this kind an open-side operation?
fn is_open_kind(k: &TradeKind) -> bool {
    matches!(
        k,
        TradeKind::Buy
            | TradeKind::Sell
            | TradeKind::BuyLimit
            | TradeKind::SellLimit
            | TradeKind::BuyStop
            | TradeKind::SellStop
    )
}

/// Read one cell at `idx` from a row's body cells; trimmed.
fn cell(cells: &[String], idx: Option<usize>) -> Option<&str> {
    idx.and_then(|i| cells.get(i)).map(|s| s.trim())
}

fn cell_required<'a>(
    cells: &'a [String],
    idx: Option<usize>,
    label: &str,
    row: u32,
) -> Result<&'a str, ParserError> {
    cell(cells, idx).ok_or_else(|| ParserError::TradeRowParse {
        row,
        reason: format!("required column '{label}' missing"),
    })
}

fn parse_time(raw: &str, row: u32) -> Result<NaiveDateTime, ParserError> {
    for fmt in ["%Y.%m.%d %H:%M:%S", "%Y.%m.%d %H:%M"] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(raw.trim(), fmt) {
            return Ok(dt);
        }
    }
    Err(ParserError::TradeRowParse {
        row,
        reason: format!("unparseable timestamp '{raw}'"),
    })
}

/// Parse one body row into an `Operation`.
fn parse_operation(
    cells: &[String],
    cols: &HashMap<ColumnKind, usize>,
    locale: Locale,
    row_num: u32,
) -> Result<Operation, ParserError> {
    let time_raw = cell_required(cells, cols.get(&ColumnKind::Time).copied(), "time", row_num)?;
    let time = parse_time(time_raw, row_num)?;
    let kind_raw = cell_required(cells, cols.get(&ColumnKind::Type).copied(), "type", row_num)?;
    let kind = classify_kind(kind_raw);
    let order_raw =
        cell_required(cells, cols.get(&ColumnKind::Order).copied(), "order", row_num)?;
    let order = order_raw
        .trim()
        .parse::<u32>()
        .map_err(|e| ParserError::TradeRowParse {
            row: row_num,
            reason: format!("order parse failed for '{order_raw}': {e}"),
        })?;
    let size = parse_decimal(
        cell_required(cells, cols.get(&ColumnKind::Size).copied(), "size", row_num)?,
        locale,
    )?;
    let price = parse_decimal(
        cell_required(cells, cols.get(&ColumnKind::Price).copied(), "price", row_num)?,
        locale,
    )?;
    let sl = parse_decimal_optional(
        cell(cells, cols.get(&ColumnKind::Sl).copied()).unwrap_or(""),
        locale,
    )?;
    let tp = parse_decimal_optional(
        cell(cells, cols.get(&ColumnKind::Tp).copied()).unwrap_or(""),
        locale,
    )?;
    let profit = parse_decimal_optional(
        cell(cells, cols.get(&ColumnKind::Profit).copied()).unwrap_or(""),
        locale,
    )?;
    let balance_after = parse_decimal_optional(
        cell(cells, cols.get(&ColumnKind::Balance).copied()).unwrap_or(""),
        locale,
    )?;
    Ok(Operation {
        time,
        kind,
        order,
        size,
        price,
        sl,
        tp,
        profit,
        balance_after,
    })
}

/// Extract every trade from the report.
pub fn extract(dom: &Html, locale: Locale) -> Result<Vec<Trade>, ParserError> {
    let (table, cols) = match find_trade_table(dom) {
        Some(x) => x,
        None => {
            // No trade table — return empty so an early-failure report
            // (e.g. zero-trade test that DIDN'T trip the suspicious
            // invariant) handles cleanly. validate_count enforces
            // alignment with header.total_trades.
            return Ok(Vec::new());
        }
    };
    let row_sel = Selector::parse("tr").expect("static selector parses");
    let cell_sel = Selector::parse("td").expect("static selector parses");
    // Operations in encounter order, grouped by Order id.
    // Use a Vec of (order_id, Operation) so we preserve insertion
    // ordering (HashMap iteration order isn't stable).
    let mut groups_order: Vec<u32> = Vec::new();
    let mut groups: HashMap<u32, Vec<Operation>> = HashMap::new();
    let mut balance_events: Vec<(NaiveDateTime, TradeKind, Decimal)> = Vec::new();

    let mut row_num: u32 = 0;
    let mut saw_header = false;
    for tr in table.select(&row_sel) {
        // Skip the header row (first row; classified via detect_columns).
        if !saw_header {
            saw_header = true;
            continue;
        }
        row_num += 1;
        let cells: Vec<String> = tr
            .select(&cell_sel)
            .map(|td| td.text().collect::<String>().trim().to_string())
            .collect();
        if cells.is_empty() {
            continue;
        }
        let op = parse_operation(&cells, &cols, locale, row_num)?;
        if is_balance_event(&op.kind) {
            // Balance row carries amount in profit OR balance_after-prev
            // — use profit if present, else balance_after.
            let amount = op.profit.unwrap_or(op.balance_after.unwrap_or(Decimal::ZERO));
            balance_events.push((op.time, op.kind.clone(), amount));
            continue;
        }
        if !groups.contains_key(&op.order) {
            groups_order.push(op.order);
        }
        groups.entry(op.order).or_default().push(op);
    }

    // Build the Trade vector in insertion order.
    let mut out: Vec<Trade> = Vec::with_capacity(groups_order.len() + balance_events.len());
    for order_id in groups_order {
        let mut ops = groups.remove(&order_id).expect("just-inserted key");
        if ops.len() == 2 {
            // Pair them — open should come before close in time.
            ops.sort_by_key(|o| o.time);
            let close = ops.pop().expect("len 2");
            let open = ops.pop().expect("len 2");
            out.push(Trade::RoundTrip { open, close });
        } else if ops.len() == 1 {
            let op = ops.pop().expect("len 1");
            // Single op = either an OpenAtEnd (open kind, no close)
            // or some weird single-line modify. Treat open kinds as
            // OpenAtEnd, others as Other (warn).
            if is_open_kind(&op.kind) {
                out.push(Trade::OpenAtEnd { open: op });
            } else {
                tracing::warn!(
                    target: "phalanx_mt4_parser::trades",
                    "single non-open op for order {order_id} ({:?}) — treating as OpenAtEnd",
                    op.kind
                );
                out.push(Trade::OpenAtEnd { open: op });
            }
        } else {
            // 3+ ops: pick the first as open, the last as close, drop
            // any in-between (modifies). This is the conservative
            // path — Phase 2's scoring engine doesn't currently need
            // SL/TP modify history.
            ops.sort_by_key(|o| o.time);
            let close = ops.pop().expect("len 3+");
            let open = ops.into_iter().next().expect("len 3+");
            out.push(Trade::RoundTrip { open, close });
        }
    }
    for (time, kind, amount) in balance_events {
        out.push(Trade::BalanceEvent { time, kind, amount });
    }
    Ok(out)
}

/// Validate that `header.total_trades` matches the round-trip count
/// in `trades`. Returns `Ok(())` on match, otherwise
/// `Err(TradeCountMismatch)` with all three counts so the user sees
/// exactly what's off.
pub fn validate_count(header: &SummaryMetrics, trades: &[Trade]) -> Result<(), ParserError> {
    let parsed_round_trips = trades
        .iter()
        .filter(|t| matches!(t, Trade::RoundTrip { .. }))
        .count() as u32;
    let unmatched_open_orders = trades
        .iter()
        .filter(|t| matches!(t, Trade::OpenAtEnd { .. }))
        .count() as u32;
    if parsed_round_trips != header.total_trades {
        return Err(ParserError::TradeCountMismatch {
            expected_from_header: header.total_trades,
            parsed_round_trips,
            unmatched_open_orders,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use std::str::FromStr;

    fn dom(html: &str) -> Html {
        Html::parse_document(html)
    }

    fn header_with_n_trades(n: u32) -> SummaryMetrics {
        SummaryMetrics {
            initial_deposit: Decimal::from_str("10000.00").unwrap(),
            total_net_profit: Decimal::ZERO,
            gross_profit: Decimal::ZERO,
            gross_loss: Decimal::ZERO,
            profit_factor: None,
            expected_payoff: None,
            absolute_drawdown: Decimal::ZERO,
            maximal_drawdown_abs: Decimal::ZERO,
            maximal_drawdown_pct: 0.0,
            relative_drawdown_pct: 0.0,
            relative_drawdown_abs: Decimal::ZERO,
            sharpe_ratio: None,
            total_trades: n,
            modelling_quality_pct: 99.90,
            symbol: "TEST".into(),
            period_label: "x".into(),
            period_start: NaiveDateTime::parse_from_str("2024-01-01 00:00:00", "%Y-%m-%d %H:%M:%S")
                .unwrap(),
            period_end: NaiveDateTime::parse_from_str("2024-12-31 23:59:00", "%Y-%m-%d %H:%M:%S")
                .unwrap(),
            spread_label: "x".into(),
        }
    }

    fn trades_html(rows: &str) -> String {
        format!(
            "<html><body><table><tr><th>#</th><th>Time</th><th>Type</th><th>Order</th><th>Size</th><th>Price</th><th>S/L</th><th>T/P</th><th>Profit</th><th>Balance</th></tr>{rows}</table></body></html>"
        )
    }

    #[test]
    fn extracts_round_trip_pair() {
        let html = trades_html(
            r#"
            <tr><td>1</td><td>2024.01.02 09:00</td><td>buy</td><td>1</td><td>0.10</td><td>2071.45</td><td>2061.45</td><td>2086.45</td><td></td><td></td></tr>
            <tr><td>2</td><td>2024.01.02 14:00</td><td>t/p</td><td>1</td><td>0.10</td><td>2086.45</td><td>2061.45</td><td>2086.45</td><td>150.00</td><td>10150.00</td></tr>
            "#,
        );
        let trades = extract(&dom(&html), Locale::Dot).unwrap();
        assert_eq!(trades.len(), 1);
        assert!(matches!(trades[0], Trade::RoundTrip { .. }));
    }

    #[test]
    fn extracts_open_at_end() {
        let html = trades_html(
            r#"
            <tr><td>1</td><td>2024.01.02 09:00</td><td>buy</td><td>1</td><td>0.10</td><td>2071.45</td><td></td><td></td><td></td><td></td></tr>
            "#,
        );
        let trades = extract(&dom(&html), Locale::Dot).unwrap();
        assert_eq!(trades.len(), 1);
        assert!(matches!(trades[0], Trade::OpenAtEnd { .. }));
    }

    #[test]
    fn pairs_by_order_not_row_position() {
        // Mix order ids — open of order 2 appears between open + close
        // of order 1 — pairing must still group correctly.
        let html = trades_html(
            r#"
            <tr><td>1</td><td>2024.01.02 09:00</td><td>buy</td><td>1</td><td>0.10</td><td>2071.45</td><td></td><td></td><td></td><td></td></tr>
            <tr><td>2</td><td>2024.01.02 10:00</td><td>sell</td><td>2</td><td>0.10</td><td>2065.20</td><td></td><td></td><td></td><td></td></tr>
            <tr><td>3</td><td>2024.01.02 14:00</td><td>t/p</td><td>1</td><td>0.10</td><td>2086.45</td><td></td><td></td><td>150.00</td><td>10150.00</td></tr>
            <tr><td>4</td><td>2024.01.02 15:00</td><td>s/l</td><td>2</td><td>0.10</td><td>2075.20</td><td></td><td></td><td>-100.00</td><td>10050.00</td></tr>
            "#,
        );
        let trades = extract(&dom(&html), Locale::Dot).unwrap();
        assert_eq!(trades.len(), 2);
        assert!(trades.iter().all(|t| matches!(t, Trade::RoundTrip { .. })));
    }

    #[test]
    fn validate_count_passes_on_match() {
        let header = header_with_n_trades(1);
        let html = trades_html(
            r#"
            <tr><td>1</td><td>2024.01.02 09:00</td><td>buy</td><td>1</td><td>0.10</td><td>2071.45</td><td></td><td></td><td></td><td></td></tr>
            <tr><td>2</td><td>2024.01.02 14:00</td><td>t/p</td><td>1</td><td>0.10</td><td>2086.45</td><td></td><td></td><td>150.00</td><td>10150.00</td></tr>
            "#,
        );
        let trades = extract(&dom(&html), Locale::Dot).unwrap();
        assert!(validate_count(&header, &trades).is_ok());
    }

    #[test]
    fn validate_count_fires_on_mismatch_with_all_counts() {
        let header = header_with_n_trades(10);
        let html = trades_html(
            r#"
            <tr><td>1</td><td>2024.01.02 09:00</td><td>buy</td><td>1</td><td>0.10</td><td>2071.45</td><td></td><td></td><td></td><td></td></tr>
            <tr><td>2</td><td>2024.01.02 14:00</td><td>t/p</td><td>1</td><td>0.10</td><td>2086.45</td><td></td><td></td><td>150.00</td><td>10150.00</td></tr>
            <tr><td>3</td><td>2024.01.03 09:00</td><td>sell</td><td>2</td><td>0.10</td><td>2071.45</td><td></td><td></td><td></td><td></td></tr>
            "#,
        );
        let trades = extract(&dom(&html), Locale::Dot).unwrap();
        let err = validate_count(&header, &trades).unwrap_err();
        match err {
            ParserError::TradeCountMismatch {
                expected_from_header,
                parsed_round_trips,
                unmatched_open_orders,
            } => {
                assert_eq!(expected_from_header, 10);
                assert_eq!(parsed_round_trips, 1);
                assert_eq!(unmatched_open_orders, 1);
            }
            other => panic!("wrong variant: {other:?}"),
        }
    }

    #[test]
    fn cyrillic_column_headers_classify() {
        assert_eq!(classify_label("Время"), Some(ColumnKind::Time));
        assert_eq!(classify_label("Тип"), Some(ColumnKind::Type));
        assert_eq!(classify_label("Ордер"), Some(ColumnKind::Order));
        assert_eq!(classify_label("Объем"), Some(ColumnKind::Size));
        assert_eq!(classify_label("Цена"), Some(ColumnKind::Price));
        assert_eq!(classify_label("Прибыль"), Some(ColumnKind::Profit));
        assert_eq!(classify_label("Баланс"), Some(ColumnKind::Balance));
        assert_eq!(classify_label("№"), Some(ColumnKind::Idx));
    }

    #[test]
    fn extracts_trades_with_cyrillic_headers() {
        let html = "<html><body><table>\
            <tr><th>№</th><th>Время</th><th>Тип</th><th>Ордер</th><th>Объем</th><th>Цена</th><th>S/L</th><th>T/P</th><th>Прибыль</th><th>Баланс</th></tr>\
            <tr><td>1</td><td>2024.01.02 09:00</td><td>buy</td><td>1</td><td>0.10</td><td>1.0850</td><td></td><td></td><td></td><td></td></tr>\
            <tr><td>2</td><td>2024.01.02 14:00</td><td>t/p</td><td>1</td><td>0.10</td><td>1.0900</td><td></td><td></td><td>50.00</td><td>10050.00</td></tr>\
            </table></body></html>";
        let trades = extract(&dom(html), Locale::Dot).unwrap();
        assert_eq!(trades.len(), 1);
    }

    #[test]
    fn shuffled_columns_still_extract_correctly() {
        // Reorder: Order before Time before Type
        let html = "<html><body><table>\
            <tr><th>Order</th><th>Time</th><th>#</th><th>Type</th><th>Size</th><th>Price</th><th>S/L</th><th>T/P</th><th>Profit</th><th>Balance</th></tr>\
            <tr><td>1</td><td>2024.01.02 09:00</td><td>1</td><td>buy</td><td>0.10</td><td>1.0850</td><td></td><td></td><td></td><td></td></tr>\
            <tr><td>1</td><td>2024.01.02 14:00</td><td>2</td><td>t/p</td><td>0.10</td><td>1.0900</td><td></td><td></td><td>50.00</td><td>10050.00</td></tr>\
            </table></body></html>";
        let trades = extract(&dom(html), Locale::Dot).unwrap();
        assert_eq!(trades.len(), 1);
        if let Trade::RoundTrip { open, close } = &trades[0] {
            assert_eq!(open.order, 1);
            assert_eq!(close.order, 1);
            assert!(matches!(open.kind, TradeKind::Buy));
        } else {
            panic!("expected RoundTrip");
        }
    }
}
