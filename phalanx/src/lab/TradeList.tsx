/**
 * Plan 01-04 — TradeList (virtualised).
 *
 * `@tanstack/react-virtual` headless virtualizer. Single scroll
 * container wrapping a `<table>` with sticky `<thead>`. Each row is
 * 32px (CSS-locked).
 *
 * Renders three Trade variants:
 *   - RoundTrip { open, close }     — TWO rows (open + close)
 *   - OpenAtEnd { open }            — one row (no Profit/Balance)
 *   - BalanceEvent { time, kind, amount } — one row (Deposit/Withdrawal)
 *
 * Helper `rowsFor(trade)` flattens to `Row[]` so the virtualizer counts
 * rendered rows, not `trades.length`.
 */
import type { Operation, Trade, TradeKind } from "@/ipc/bindings";
import { useVirtualizer } from "@tanstack/react-virtual";
import { useMemo, useRef } from "react";

const ROW_HEIGHT = 32;
const OVERSCAN = 8;

type Row =
  | { kind: "open"; op: Operation; tradeIndex: number }
  | { kind: "close"; op: Operation; tradeIndex: number }
  | { kind: "open_at_end"; op: Operation; tradeIndex: number }
  | { kind: "balance"; time: string; tradeKind: TradeKind; amount: string; tradeIndex: number };

function tradeKindLabel(k: TradeKind): string {
  if (k.kind === "other") return k.label;
  return k.kind.replace(/_/g, " ");
}

function rowsFor(trade: Trade, tradeIndex: number): Row[] {
  if (trade.type === "round_trip") {
    return [
      { kind: "open", op: trade.open, tradeIndex },
      { kind: "close", op: trade.close, tradeIndex },
    ];
  }
  if (trade.type === "open_at_end") {
    return [{ kind: "open_at_end", op: trade.open, tradeIndex }];
  }
  // balance_event
  return [
    {
      kind: "balance",
      time: trade.time,
      tradeKind: trade.kind,
      amount: trade.amount,
      tradeIndex,
    },
  ];
}

function fmtMoney(s: string | null): string {
  if (s === null) return "";
  const n = Number.parseFloat(s);
  if (!Number.isFinite(n)) return s;
  const sign = n < 0 ? "-" : "";
  const abs = Math.abs(n);
  return `${sign}$${abs.toLocaleString(undefined, { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
}

function fmtTime(iso: string): string {
  try {
    return new Date(iso).toLocaleString(undefined, {
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });
  } catch {
    return iso;
  }
}

export interface TradeListProps {
  trades: Trade[];
}

export function TradeList({ trades }: TradeListProps) {
  const parentRef = useRef<HTMLDivElement>(null);

  const rows = useMemo<Row[]>(() => {
    const out: Row[] = [];
    for (let i = 0; i < trades.length; i++) {
      const t = trades[i]!;
      for (const r of rowsFor(t, i)) out.push(r);
    }
    return out;
  }, [trades]);

  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: OVERSCAN,
  });

  if (rows.length === 0) {
    return (
      <div className="phalanx-trade-list" data-testid="trade-list">
        <div className="phalanx-trade-list__empty">No trades in this report.</div>
      </div>
    );
  }

  const items = virtualizer.getVirtualItems();
  const totalSize = virtualizer.getTotalSize();
  const paddingTop = items.length > 0 ? items[0]!.start : 0;
  const paddingBottom = items.length > 0 ? totalSize - items[items.length - 1]!.end : 0;

  return (
    <div ref={parentRef} className="phalanx-trade-list" data-testid="trade-list">
      <table className="phalanx-trade-list__table">
        <thead>
          <tr>
            <th>#</th>
            <th>Time</th>
            <th>Kind</th>
            <th>Order</th>
            <th>Size</th>
            <th>Price</th>
            <th>S/L</th>
            <th>T/P</th>
            <th>Profit</th>
            <th>Balance</th>
          </tr>
        </thead>
        <tbody>
          {paddingTop > 0 && (
            <tr aria-hidden="true">
              <td colSpan={10} style={{ height: paddingTop, padding: 0, border: 0 }} />
            </tr>
          )}
          {items.map((vi) => {
            const row = rows[vi.index]!;
            return renderRow(row, vi.index);
          })}
          {paddingBottom > 0 && (
            <tr aria-hidden="true">
              <td colSpan={10} style={{ height: paddingBottom, padding: 0, border: 0 }} />
            </tr>
          )}
        </tbody>
      </table>
    </div>
  );
}

function renderRow(row: Row, idx: number) {
  const num = row.tradeIndex + 1;
  if (row.kind === "balance") {
    return (
      <tr
        key={`${idx}-${row.kind}`}
        className="phalanx-trade-list__row phalanx-trade-list__row--balance"
        data-testid="trade-row"
      >
        <td>{num}</td>
        <td>{fmtTime(row.time)}</td>
        <td>{tradeKindLabel(row.tradeKind)}</td>
        <td />
        <td />
        <td />
        <td />
        <td />
        <td>{fmtMoney(row.amount)}</td>
        <td />
      </tr>
    );
  }
  if (row.kind === "close") {
    const profit = row.op.profit;
    const profitClass =
      profit !== null && Number.parseFloat(profit) >= 0
        ? "phalanx-trade-list__profit-pos"
        : "phalanx-trade-list__profit-neg";
    return (
      <tr
        key={`${idx}-${row.kind}`}
        className="phalanx-trade-list__row phalanx-trade-list__row--close"
        data-testid="trade-row"
      >
        <td>{num}</td>
        <td>{fmtTime(row.op.time)}</td>
        <td>{tradeKindLabel(row.op.kind)}</td>
        <td>{row.op.order}</td>
        <td>{row.op.size}</td>
        <td>{row.op.price}</td>
        <td>{row.op.sl ?? ""}</td>
        <td>{row.op.tp ?? ""}</td>
        <td className={profitClass}>{fmtMoney(profit)}</td>
        <td>{fmtMoney(row.op.balance_after)}</td>
      </tr>
    );
  }
  // open or open_at_end
  return (
    <tr
      key={`${idx}-${row.kind}`}
      className="phalanx-trade-list__row phalanx-trade-list__row--open"
      data-testid="trade-row"
    >
      <td>{num}</td>
      <td>{fmtTime(row.op.time)}</td>
      <td>{tradeKindLabel(row.op.kind)}</td>
      <td>{row.op.order}</td>
      <td>{row.op.size}</td>
      <td>{row.op.price}</td>
      <td>{row.op.sl ?? ""}</td>
      <td>{row.op.tp ?? ""}</td>
      <td />
      <td />
    </tr>
  );
}

export default TradeList;
