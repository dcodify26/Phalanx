# Phalanx MT4 Parser — Broker Fixtures

This directory holds the broker `.htm` fixtures that gate the
`phalanx-mt4-parser` crate's CI. Snapshot tests in
`tests/snapshot.rs` parse each fixture and compare against a
committed `tests/snapshots/<test>.snap` file; any drift fails the
build.

The Phase 1 exit gate (per `ROADMAP.md` Phase 1 success criteria #2)
requires **at least 5 broker fixtures, including ≥ 1 EU decimal-comma
and ≥ 1 with non-Latin column headers.** This directory ships 5
single-run fixtures + 1 optimisation-run fixture — the full Phase 1
matrix.

## Provenance

Every fixture in this directory is **synthesised** for Phase 1 by
`_generate_fixtures.py`. They mirror the visible structure of each
broker's known Strategy Tester output template (header layout, column
labels, broker line format) but the trade list is procedurally
generated against a known seed so the parser exercises real arithmetic
+ a chronological trade stream + a sufficiently-large numeric-cell
sample for the locale detector.

**Why synthesised?** Generating real broker exports requires running
MT4 against demo accounts with the bundled "Phalanx Sample EA",
collecting Strategy Tester reports across ≥ 5 brokers, and confirming
each broker's redistribution policy permits public-fixture use.
That's a full Phase 1.x quality-of-life pass — out of scope for the
Phase 1 plan-execute task that owns the parser keystone.

The synthesis approach is honest about that — fixture acquisition is
a Phase 1.x deliverable. When real broker exports replace these
synthetic fixtures:

1. Copy the new `.htm` file into this directory (same name).
2. Run `cargo insta test --accept` after MANUAL diff review.
3. Commit the new `.snap` files alongside the new fixture.
4. Update this README's "Provenance" entry for that fixture.

## Fixtures

| File | Broker | Account | Symbol | Period | MT4 Build | Encoding | Locale | Header lang | Notes |
|------|--------|---------|--------|--------|-----------|----------|--------|-------------|-------|
| `icmarkets-xauusd-2024-12.htm` | IC Markets | Demo | XAUUSD | 2024 (1H) | 1380 | UTF-8 | Decimal-dot | English | 200 round-trips, modelling quality 99.90% — primary fixture |
| `pepperstone-eurusd-2023-h2.htm` | Pepperstone | Demo01 | EURUSD | 2023 H2 (4H) | 1431 | UTF-8 | **Decimal-comma** | English | EU locale + English headers — proves locale != UI language |
| `xm-gbpjpy-2024-q4.htm` | XM Global | Demo 7 | GBPJPY | 2024 Q4 (M30) | 1410 | UTF-8 | **Decimal-comma** | English | Second comma-locale broker, JPY pair |
| `exness-xauusd-2024-h1.htm` | Exness | MT4Real4 (Демо) | XAUUSD | 2024 H1 (1H) | 1310 | **Windows-1251** | Decimal-dot | **Cyrillic columns** | Non-Latin column headers gate; `№`, `Время`, `Тип`, `Ордер`, `Объем`, `Цена`, `Прибыль`, `Баланс` — exercises the column-classifier RU branch + encoding detector's meta-charset path |
| `icmarkets-eurusd-2024-q3.htm` | IC Markets | Demo02 | EURUSD | 2024 Q3 (M15) | 1380 | UTF-8 | Decimal-dot | English | Second decimal-dot broker, different broker line — proves decimal-dot isn't IC-Markets-XAUUSD-specific |
| `alpari-eurusd-2024-q2-optimization.htm` | Alpari | Demo | EURUSD | 2024 Q2 (1H) | 1340 | UTF-8 | Decimal-dot | English | Optimisation report with 8 parameter sets — INGEST-07 gate |

## Locale × encoding × header-language coverage matrix

| Axis | Coverage |
|------|----------|
| Decimal-dot (US/UK/AU) | 3 fixtures (icmarkets-xauusd, exness-xauusd, icmarkets-eurusd) |
| Decimal-comma (EU) | 2 fixtures (pepperstone-eurusd, xm-gbpjpy) |
| UTF-8 | 5 fixtures |
| Windows-1251 (Cyrillic) | 1 fixture (exness-xauusd) |
| Latin column headers | 5 fixtures |
| Cyrillic column headers | 1 fixture (exness-xauusd) |
| Single-run report | 5 fixtures |
| Optimisation report | 1 fixture (alpari) |

## License

**Synthesised fixtures (current Phase 1 set):** Phalanx-original. Free
to redistribute under the project's licence.

**Real broker reports (when Phase 1.x swaps these in):** Strategy
Tester output is owned by the user (the trader who ran the EA against
their own demo account); demo broker reports may be redistributed for
parser fixtures per most broker ToS — but **verify per broker** before
public distribution. When a real-broker fixture is added, append a
broker-ToS citation note to its row in the table above.

## Acquisition guide (for Phase 1.x real-broker swap)

1. Install a demo account at the target broker. Demo only — never
   live; `phalanx-domain::AccountKind` has no `Live` variant by design
   (COMPL-03).
2. Install the `Phalanx Sample EA` from the project's `mql4/` directory
   (Phase 3 deliverable; until then, use any simple EMA-cross EA that
   fires ≥ 50 trades over the chosen period).
3. Open MT4 → Strategy Tester (`Ctrl+R`). Configure:
   - Expert Advisor: `Phalanx Sample EA`
   - Symbol + period to match this directory's existing fixture for
     that broker (so the snapshot diff stays focused on parser
     differences, not strategy differences).
   - Model: "Every tick" (the most-precise tick model) — modelling
     quality should land ≥ 90% to clear Tournament floor.
   - Backtest range: same as the existing fixture.
4. Run the test to completion. Report → "Save as Report..." (saves
   `.htm` + the embedded GIF chart). Save into this directory using
   the same filename as the synthesised fixture you're replacing.
5. Run `cargo insta test --accept` and **manually review** every
   `.snap` diff — confirm the only changes are real-broker artefacts
   (timestamps, exact prices) and not parser-shape regressions.
6. Update this README: change the fixture's "Provenance" row to
   "Real export from `<broker name>` <date>", note the redistribution
   policy you've verified.
7. Commit the new `.htm` + the new `.snap` files in one commit.

## Phase 1 exit-gate checklist

- [x] ≥ 5 broker fixtures committed.
- [x] ≥ 1 EU decimal-comma fixture (Pepperstone, XM).
- [x] ≥ 1 non-Latin column-header fixture (Exness).
- [x] ≥ 1 optimisation-report fixture (Alpari).
- [x] All fixtures have a snapshot test in `tests/snapshot.rs` named
      after the fixture slug.
- [x] `cargo nextest run -p phalanx-mt4-parser --test snapshot` passes
      6 tests.

## Re-generating the synthesised fixtures

The generator is committed alongside the fixtures so the synthesis is
reproducible:

```bash
cd phalanx/src-tauri/crates/phalanx-mt4-parser/tests/fixtures
python _generate_fixtures.py
```

After re-running the generator, the snapshots will likely diff (RNG
seeds make trade timing deterministic but small generator changes
move every cell). Run `cargo insta test --accept` after manual
review.
