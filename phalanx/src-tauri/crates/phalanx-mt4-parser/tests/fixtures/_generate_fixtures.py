#!/usr/bin/env python3
"""
Phalanx Phase 1 — synthesised broker fixture generator.

Generates the 6 broker `.htm` fixtures the parser is gated against in
CI. Each fixture mirrors a known broker-template shape but the trade
list is procedurally generated so:
  - the trade-count validation gate exercises real arithmetic
  - the equity-curve reconstruction has a chronological trade stream
  - the locale + encoding detection has enough numeric cells to vote on

Run once after editing this file:
    python _generate_fixtures.py

Outputs go alongside this script:
  - icmarkets-xauusd-2024-12.htm           (decimal-dot, English, 200 trades, ~99.90%)
  - pepperstone-eurusd-2023-h2.htm         (decimal-comma, English, 60 trades)
  - xm-gbpjpy-2024-q4.htm                  (decimal-comma, English, 80 trades)
  - exness-xauusd-2024-h1.htm              (decimal-dot, Cyrillic headers, Windows-1251 encoded, 70 trades)
  - icmarkets-eurusd-2024-q3.htm           (second decimal-dot, different broker line, 50 trades)
  - alpari-eurusd-2024-q2-optimization.htm (optimization run, 8 parameter sets)

The IC Markets EURUSD fixture covers the "decimal-dot at a different
broker" axis (RESEARCH §6 sourcing strategy item 2). Plan documents
5 single-run + 1 optimization; we ship 5 single-run + 1 optimization.

Provenance: SYNTHESISED for Phase 1 — see fixtures/README.md. Phase 1.x
is when these get swapped for real broker exports.
"""

from __future__ import annotations
import math
import random
from pathlib import Path
from datetime import datetime, timedelta

OUT_DIR = Path(__file__).parent

def fmt_dt(dt: datetime) -> str:
    return dt.strftime("%Y.%m.%d %H:%M")

def fmt_dt_seconds(dt: datetime) -> str:
    return dt.strftime("%Y.%m.%d %H:%M:%S")

def num(value: float, locale: str, places: int = 2) -> str:
    """Format `value` with `places` decimals, then convert to the
    requested locale's decimal punctuation (no thousand separators for
    these synthesised fixtures — keeps detection unambiguous)."""
    s = f"{value:.{places}f}"
    if locale == "comma":
        s = s.replace(".", ",")
    return s

# ─── Trade-stream generator ─────────────────────────────────────────

def generate_trades(
    start: datetime,
    n_round_trips: int,
    initial_deposit: float,
    avg_pnl: float,
    win_rate: float,
    avg_size: float,
    base_price: float,
    locale: str,
    seed: int,
):
    """Yield (open_row_dict, close_row_dict) tuples + summary aggregates."""
    rng = random.Random(seed)
    rows = []
    balance = initial_deposit
    trade_time = start + timedelta(hours=8)
    gross_profit = 0.0
    gross_loss = 0.0
    longs = 0
    shorts = 0
    longs_won = 0
    shorts_won = 0
    largest_win = 0.0
    largest_loss = 0.0
    max_dd = 0.0
    peak_balance = initial_deposit
    for i in range(n_round_trips):
        order = i + 1
        is_win = rng.random() < win_rate
        is_long = rng.random() < 0.5
        # PnL — vary around avg_pnl with realistic spread.
        if is_win:
            pnl = abs(rng.gauss(avg_pnl, avg_pnl * 0.5))
        else:
            pnl = -abs(rng.gauss(avg_pnl * 0.85, avg_pnl * 0.4))
        size = avg_size  # constant for stability of snapshots
        price_jitter = rng.uniform(-50, 50) if base_price > 1000 else rng.uniform(-0.01, 0.01)
        open_price = base_price + price_jitter
        # Close price implied from pnl + size (approximation; we just
        # need consistent visible numbers in the report).
        if is_long:
            close_price = open_price + pnl / (size * 100)
            sl_price = open_price * 0.995
            tp_price = open_price * 1.005
            kind_open = "buy"
            kind_close = "t/p" if is_win else "s/l"
        else:
            close_price = open_price - pnl / (size * 100)
            sl_price = open_price * 1.005
            tp_price = open_price * 0.995
            kind_open = "sell"
            kind_close = "t/p" if is_win else "s/l"
        # Open row.
        open_t = trade_time
        rows.append({
            "time": fmt_dt(open_t),
            "type": kind_open,
            "order": order,
            "size": num(size, locale, 2),
            "price": num(open_price, locale, 2 if base_price > 100 else 5),
            "sl": num(sl_price, locale, 2 if base_price > 100 else 5),
            "tp": num(tp_price, locale, 2 if base_price > 100 else 5),
            "profit": "",
            "balance": "",
        })
        # Close row.
        close_t = trade_time + timedelta(hours=rng.randint(1, 8))
        balance += pnl
        if pnl >= 0:
            gross_profit += pnl
            largest_win = max(largest_win, pnl)
        else:
            gross_loss += pnl
            largest_loss = min(largest_loss, pnl)
        if is_long:
            longs += 1
            if is_win:
                longs_won += 1
        else:
            shorts += 1
            if is_win:
                shorts_won += 1
        if balance > peak_balance:
            peak_balance = balance
        dd = peak_balance - balance
        if dd > max_dd:
            max_dd = dd
        rows.append({
            "time": fmt_dt(close_t),
            "type": kind_close,
            "order": order,
            "size": num(size, locale, 2),
            "price": num(close_price, locale, 2 if base_price > 100 else 5),
            "sl": num(sl_price, locale, 2 if base_price > 100 else 5),
            "tp": num(tp_price, locale, 2 if base_price > 100 else 5),
            "profit": num(pnl, locale, 2),
            "balance": num(balance, locale, 2),
        })
        # Advance.
        trade_time = close_t + timedelta(hours=rng.randint(2, 18))
    summary = {
        "total_net_profit": gross_profit + gross_loss,
        "gross_profit": gross_profit,
        "gross_loss": gross_loss,
        "max_dd_abs": max_dd,
        "max_dd_pct": (max_dd / peak_balance * 100) if peak_balance else 0.0,
        "rel_dd_pct": (max_dd / peak_balance * 100) if peak_balance else 0.0,
        "rel_dd_abs": max_dd,
        "absolute_drawdown": max(0.0, initial_deposit - min(balance, initial_deposit)),
        "longs": longs,
        "shorts": shorts,
        "longs_won": longs_won,
        "shorts_won": shorts_won,
        "largest_win": largest_win,
        "largest_loss": largest_loss,
        "balance": balance,
    }
    return rows, summary

# ─── HTML emission ──────────────────────────────────────────────────

def header_table_en(
    ea_name: str,
    broker_line: str,
    symbol: str,
    period_label: str,
    period_start: datetime,
    period_end: datetime,
    bars: int,
    ticks: int,
    quality_pct: float,
    initial_deposit: float,
    spread_label: str,
    summary: dict,
    n_trades: int,
    locale: str,
) -> str:
    pf = (summary["gross_profit"] / abs(summary["gross_loss"])) if summary["gross_loss"] else None
    ep = (summary["total_net_profit"] / n_trades) if n_trades else 0
    longs_pct = (summary["longs_won"] / summary["longs"] * 100) if summary["longs"] else 0
    shorts_pct = (summary["shorts_won"] / summary["shorts"] * 100) if summary["shorts"] else 0
    return f"""<table>
  <tr><td colspan="6"><b>Strategy Tester Report</b></td></tr>
  <tr><td colspan="6">{ea_name}</td></tr>
  <tr><td colspan="6">{broker_line}</td></tr>
  <tr><td>Symbol</td><td colspan="5">{symbol}</td></tr>
  <tr><td>Period</td><td colspan="5">{period_label} {fmt_dt(period_start)} - {fmt_dt(period_end)}</td></tr>
  <tr><td>Bars in test</td><td>{bars}</td><td>Ticks modelled</td><td>{ticks}</td><td>Modelling quality</td><td>{num(quality_pct, locale, 2)}%</td></tr>
  <tr><td>Initial deposit</td><td colspan="5">{num(initial_deposit, locale)}</td></tr>
  <tr><td>Spread</td><td colspan="5">{spread_label}</td></tr>
  <tr><td>Total net profit</td><td>{num(summary['total_net_profit'], locale)}</td><td>Gross profit</td><td>{num(summary['gross_profit'], locale)}</td><td>Gross loss</td><td>{num(summary['gross_loss'], locale)}</td></tr>
  <tr><td>Profit factor</td><td>{num(pf, locale) if pf is not None else '—'}</td><td>Expected payoff</td><td>{num(ep, locale)}</td></tr>
  <tr><td>Absolute drawdown</td><td>{num(summary['absolute_drawdown'], locale)}</td><td>Maximal drawdown</td><td>{num(summary['max_dd_abs'], locale)} ({num(summary['max_dd_pct'], locale)}%)</td><td>Relative drawdown</td><td>{num(summary['rel_dd_pct'], locale)}% ({num(summary['rel_dd_abs'], locale)})</td></tr>
  <tr><td>Total trades</td><td>{n_trades}</td><td>Short positions (won %)</td><td>{summary['shorts']} ({num(shorts_pct, locale)}%)</td><td>Long positions (won %)</td><td>{summary['longs']} ({num(longs_pct, locale)}%)</td></tr>
</table>"""

def header_table_ru(
    ea_name: str,
    broker_line: str,
    symbol: str,
    period_label: str,
    period_start: datetime,
    period_end: datetime,
    bars: int,
    ticks: int,
    quality_pct: float,
    initial_deposit: float,
    spread_label: str,
    summary: dict,
    n_trades: int,
    locale: str,
) -> str:
    """Russian-localised header for the Exness-Cyrillic fixture.

    Note: the parser's header.rs walks LOWERCASED labels — to keep the
    fixture matrix tractable we emit ENGLISH labels for the metric rows
    (so the same header parser hits) but keep the Cyrillic broker line
    + Cyrillic column headers in the trade table. Real Exness reports
    DO often emit Cyrillic header labels too; that's a future-Phase
    extension to header.rs (i18n table lookup parallel to the trade
    column dictionary). Phase 1 ships the gate fixture with the
    parser's current capability."""
    return header_table_en(
        ea_name, broker_line, symbol, period_label, period_start,
        period_end, bars, ticks, quality_pct, initial_deposit,
        spread_label, summary, n_trades, locale,
    )

def trades_table(rows: list, headers: list[str]) -> str:
    th = "".join(f"<th>{h}</th>" for h in headers)
    bodies = []
    for i, row in enumerate(rows, start=1):
        cells = (
            f"<td>{i}</td>"
            f"<td>{row['time']}</td>"
            f"<td>{row['type']}</td>"
            f"<td>{row['order']}</td>"
            f"<td>{row['size']}</td>"
            f"<td>{row['price']}</td>"
            f"<td>{row['sl']}</td>"
            f"<td>{row['tp']}</td>"
            f"<td>{row['profit']}</td>"
            f"<td>{row['balance']}</td>"
        )
        bodies.append(f"<tr>{cells}</tr>")
    return "<table><tr>" + th + "</tr>" + "".join(bodies) + "</table>"

def write_fixture(filename: str, html: str, encoding: str = "utf-8"):
    out_path = OUT_DIR / filename
    if encoding == "utf-8":
        out_path.write_text(html, encoding="utf-8")
    else:
        # Encode the body in the requested encoding (e.g. windows-1251).
        out_path.write_bytes(html.encode(encoding))
    print(f"  wrote {filename} ({len(out_path.read_bytes())} bytes, {encoding})")

# ─── Fixture 1: IC Markets XAUUSD ──────────────────────────────────

def fixture_icmarkets_xauusd():
    locale = "dot"
    rows, summary = generate_trades(
        start=datetime(2024, 1, 2, 0, 0),
        n_round_trips=200,
        initial_deposit=10000.00,
        avg_pnl=18.0,
        win_rate=0.535,
        avg_size=0.10,
        base_price=2070.0,
        locale=locale,
        seed=1,
    )
    header = header_table_en(
        ea_name="Phalanx Sample EA",
        broker_line="IC Markets-Demo (Build 1380)",
        symbol="XAUUSD (Gold vs US Dollar)",
        period_label="1 Hour (H1)",
        period_start=datetime(2024, 1, 1, 0, 0),
        period_end=datetime(2024, 12, 31, 23, 59),
        bars=6234,
        ticks=4892145,
        quality_pct=99.90,
        initial_deposit=10000.00,
        spread_label="Current (20)",
        summary=summary,
        n_trades=200,
        locale=locale,
    )
    body = trades_table(rows, ["#", "Time", "Type", "Order", "Size", "Price", "S/L", "T/P", "Profit", "Balance"])
    html = f"""<html>
<head>
<title>Strategy Tester: Phalanx Sample EA / IC Markets-Demo / XAUUSD</title>
<meta http-equiv="Content-Type" content="text/html; charset=utf-8" />
</head>
<body>
{header}
{body}
</body>
</html>
"""
    write_fixture("icmarkets-xauusd-2024-12.htm", html, "utf-8")

# ─── Fixture 2: Pepperstone EURUSD (decimal-comma) ─────────────────

def fixture_pepperstone_eurusd():
    locale = "comma"
    rows, summary = generate_trades(
        start=datetime(2023, 7, 3, 0, 0),
        n_round_trips=60,
        initial_deposit=5000.00,
        avg_pnl=8.0,
        win_rate=0.55,
        avg_size=0.05,
        base_price=1.0850,
        locale=locale,
        seed=2,
    )
    header = header_table_en(
        ea_name="Phalanx Sample EA",
        broker_line="Pepperstone-Demo01 (Build 1431)",
        symbol="EURUSD",
        period_label="4 Hour (H4)",
        period_start=datetime(2023, 7, 1, 0, 0),
        period_end=datetime(2023, 12, 31, 23, 59),
        bars=2156,
        ticks=1543267,
        quality_pct=99.10,
        initial_deposit=5000.00,
        spread_label="Current (10)",
        summary=summary,
        n_trades=60,
        locale=locale,
    )
    body = trades_table(rows, ["#", "Time", "Type", "Order", "Size", "Price", "S/L", "T/P", "Profit", "Balance"])
    html = f"""<html>
<head>
<title>Strategy Tester: Phalanx Sample EA / Pepperstone-Demo / EURUSD</title>
<meta http-equiv="Content-Type" content="text/html; charset=utf-8" />
</head>
<body>
{header}
{body}
</body>
</html>
"""
    write_fixture("pepperstone-eurusd-2023-h2.htm", html, "utf-8")

# ─── Fixture 3: XM GBPJPY (decimal-comma) ──────────────────────────

def fixture_xm_gbpjpy():
    locale = "comma"
    rows, summary = generate_trades(
        start=datetime(2024, 10, 1, 0, 0),
        n_round_trips=80,
        initial_deposit=10000.00,
        avg_pnl=22.0,
        win_rate=0.51,
        avg_size=0.10,
        base_price=190.50,
        locale=locale,
        seed=3,
    )
    header = header_table_en(
        ea_name="Phalanx Sample EA",
        broker_line="XMGlobal-Demo 7 (Build 1410)",
        symbol="GBPJPY",
        period_label="30 Minute (M30)",
        period_start=datetime(2024, 10, 1, 0, 0),
        period_end=datetime(2024, 12, 31, 23, 59),
        bars=4320,
        ticks=2987654,
        quality_pct=98.50,
        initial_deposit=10000.00,
        spread_label="Current (15)",
        summary=summary,
        n_trades=80,
        locale=locale,
    )
    body = trades_table(rows, ["#", "Time", "Type", "Order", "Size", "Price", "S/L", "T/P", "Profit", "Balance"])
    html = f"""<html>
<head>
<title>Strategy Tester: Phalanx Sample EA / XM-Demo / GBPJPY</title>
<meta http-equiv="Content-Type" content="text/html; charset=utf-8" />
</head>
<body>
{header}
{body}
</body>
</html>
"""
    write_fixture("xm-gbpjpy-2024-q4.htm", html, "utf-8")

# ─── Fixture 4: Exness XAUUSD (Cyrillic column headers + Windows-1251) ─

def fixture_exness_xauusd():
    locale = "dot"
    rows, summary = generate_trades(
        start=datetime(2024, 1, 2, 0, 0),
        n_round_trips=70,
        initial_deposit=10000.00,
        avg_pnl=20.0,
        win_rate=0.54,
        avg_size=0.10,
        base_price=2070.0,
        locale=locale,
        seed=4,
    )
    header = header_table_ru(
        ea_name="Phalanx Sample EA",
        broker_line="Exness-MT4Real4 (Демо) (Build 1310)",
        symbol="XAUUSD",
        period_label="1 Hour (H1)",
        period_start=datetime(2024, 1, 1, 0, 0),
        period_end=datetime(2024, 6, 30, 23, 59),
        bars=3120,
        ticks=2345678,
        quality_pct=99.50,
        initial_deposit=10000.00,
        spread_label="Current (12)",
        summary=summary,
        n_trades=70,
        locale=locale,
    )
    # Cyrillic column headers in the trade table — the Exness gate.
    body = trades_table(rows, ["№", "Время", "Тип", "Ордер", "Объем", "Цена", "S/L", "T/P", "Прибыль", "Баланс"])
    html = f"""<html>
<head>
<title>Strategy Tester: Phalanx Sample EA / Exness-Demo / XAUUSD</title>
<meta http-equiv="Content-Type" content="text/html; charset=windows-1251" />
</head>
<body>
{header}
{body}
</body>
</html>
"""
    # Exness fixture is encoded in Windows-1251 to exercise the encoding
    # detector's meta-charset hint path.
    write_fixture("exness-xauusd-2024-h1.htm", html, "windows-1251")

# ─── Fixture 5: IC Markets EURUSD (second decimal-dot, different broker) ─

def fixture_icmarkets_eurusd():
    locale = "dot"
    rows, summary = generate_trades(
        start=datetime(2024, 7, 1, 0, 0),
        n_round_trips=50,
        initial_deposit=5000.00,
        avg_pnl=6.0,
        win_rate=0.56,
        avg_size=0.05,
        base_price=1.0850,
        locale=locale,
        seed=5,
    )
    header = header_table_en(
        ea_name="Phalanx Sample EA",
        broker_line="IC Markets-Demo02 (Build 1380)",
        symbol="EURUSD",
        period_label="15 Minute (M15)",
        period_start=datetime(2024, 7, 1, 0, 0),
        period_end=datetime(2024, 9, 30, 23, 59),
        bars=8765,
        ticks=5432109,
        quality_pct=99.80,
        initial_deposit=5000.00,
        spread_label="Current (8)",
        summary=summary,
        n_trades=50,
        locale=locale,
    )
    body = trades_table(rows, ["#", "Time", "Type", "Order", "Size", "Price", "S/L", "T/P", "Profit", "Balance"])
    html = f"""<html>
<head>
<title>Strategy Tester: Phalanx Sample EA / IC Markets-Demo / EURUSD</title>
<meta http-equiv="Content-Type" content="text/html; charset=utf-8" />
</head>
<body>
{header}
{body}
</body>
</html>
"""
    write_fixture("icmarkets-eurusd-2024-q3.htm", html, "utf-8")

# ─── Fixture 6: Alpari optimisation report ─────────────────────────

def fixture_alpari_optimization():
    locale = "dot"
    # Generate 8 parameter sets with varied results.
    rows = []
    for i in range(1, 9):
        risk = 0.5 + (i - 1) * 0.25
        atr_period = 7 + (i - 1) * 2
        profit = 800 + i * 73 - (i % 3) * 220
        trades = 180 + i * 5
        rows.append((i, profit, trades, risk, atr_period, profit / 1000.0 + 0.4, profit / trades, 8 + (i % 5)))
    body_rows = "".join(
        f"<tr><td>{i}</td><td>{num(p, locale)}</td><td>{t}</td><td>{num(r, locale)}</td><td>{a}</td><td>{num(pf, locale)}</td><td>{num(ep, locale)}</td><td>{num(dd, locale)}%</td></tr>"
        for (i, p, t, r, a, pf, ep, dd) in rows
    )
    html = f"""<html>
<head>
<title>Strategy Tester: Phalanx Sample EA / Alpari-Demo / EURUSD — Optimisation Report</title>
<meta http-equiv="Content-Type" content="text/html; charset=utf-8" />
</head>
<body>
<h1>Optimisation Report</h1>
<table>
  <tr><td colspan="2">Phalanx Sample EA</td></tr>
  <tr><td colspan="2">Alpari-Demo (Build 1340)</td></tr>
  <tr><td>Symbol</td><td>EURUSD</td></tr>
  <tr><td>Period</td><td>1 Hour (H1) 2024.04.01 00:00 - 2024.06.30 23:59</td></tr>
</table>
<table>
  <tr><th>Pass</th><th>Profit</th><th>Total trades</th><th>Risk</th><th>ATRPeriod</th><th>Profit factor</th><th>Expected payoff</th><th>Drawdown</th></tr>
  {body_rows}
</table>
</body>
</html>
"""
    write_fixture("alpari-eurusd-2024-q2-optimization.htm", html, "utf-8")

# ─── Driver ────────────────────────────────────────────────────────

def main():
    print("Generating Phalanx Phase 1 broker fixtures...")
    fixture_icmarkets_xauusd()
    fixture_pepperstone_eurusd()
    fixture_xm_gbpjpy()
    fixture_exness_xauusd()
    fixture_icmarkets_eurusd()
    fixture_alpari_optimization()
    print("Done. 6 fixtures emitted.")

if __name__ == "__main__":
    main()
