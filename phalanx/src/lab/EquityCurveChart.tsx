/**
 * Plan 01-04 — EquityCurveChart (INGEST-05 surface).
 *
 * Lightweight Charts v5 wrapper. Reconstructed from the trade-list
 * `EquityPoint[]` payload (Decimal-as-string for time + balance).
 *
 * - Time conversion: ISO 8601 → Unix seconds for Lightweight Charts.
 * - Decimal balance string → number via parseFloat (display-side; the
 *   server keeps precision math).
 * - LTTB downsample to 500 points when input > 500 (per CONTEXT).
 *
 * Cleanup: chart.remove() in the useEffect cleanup. No memory leaks
 * across re-renders.
 */
import type { EquityPoint } from "@/ipc/bindings";
import { type IChartApi, ColorType, LineSeries, createChart } from "lightweight-charts";
import { useEffect, useRef } from "react";
import { type Pt, lttb } from "./lttb";

const DOWNSAMPLE_THRESHOLD = 500;

export interface EquityCurveChartProps {
  points: EquityPoint[];
  fullScreen?: boolean;
}

function isoToUnixSeconds(iso: string): number {
  // EquityPoint.time arrives as an ISO 8601 string (NaiveDateTime
  // serialised via chrono). Treat as UTC.
  const ms = Date.parse(iso);
  return Math.floor(ms / 1000);
}

export function EquityCurveChart({ points, fullScreen }: EquityCurveChartProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const chartRef = useRef<IChartApi | null>(null);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;
    const chart = createChart(container, {
      layout: {
        background: { type: ColorType.Solid, color: "#0c0c0c" },
        textColor: "#a0a0a0",
        fontFamily: "ui-sans-serif, system-ui, -apple-system, sans-serif",
        fontSize: 11,
      },
      grid: {
        vertLines: { color: "#1a1a1a" },
        horzLines: { color: "#1a1a1a" },
      },
      rightPriceScale: { borderColor: "#2a2a2a" },
      timeScale: { borderColor: "#2a2a2a" },
      autoSize: true,
    });
    chartRef.current = chart;

    // Convert points → LTTB-compatible Pt[]; downsample if over threshold.
    const pts: Pt[] = points.map((p) => ({
      time: isoToUnixSeconds(p.time),
      value: Number.parseFloat(p.balance),
    }));
    const sampled = pts.length > DOWNSAMPLE_THRESHOLD ? lttb(pts, DOWNSAMPLE_THRESHOLD) : pts;

    // Lightweight Charts wants strictly increasing UNIX-second times.
    // Equity points may share a second on rapid trades; collapse dupes
    // by keeping the last-balance reading per second.
    const dedup: Pt[] = [];
    let lastTime = -Infinity;
    for (const p of sampled) {
      if (p.time > lastTime) {
        dedup.push(p);
        lastTime = p.time;
      } else {
        // Same second — overwrite the last reading.
        dedup[dedup.length - 1] = p;
      }
    }

    const series = chart.addSeries(LineSeries, {
      color: "#c9a84a",
      lineWidth: 2,
      priceFormat: { type: "price", precision: 2, minMove: 0.01 },
    });
    // biome-ignore lint/suspicious/noExplicitAny: lightweight-charts time accepts UTCTimestamp (number) directly
    series.setData(dedup.map((p) => ({ time: p.time as any, value: p.value })));
    chart.timeScale().fitContent();

    return () => {
      chart.remove();
      chartRef.current = null;
    };
  }, [points]);

  return (
    <div
      ref={containerRef}
      className={`phalanx-equity-chart ${fullScreen ? "phalanx-equity-chart--fullscreen" : ""}`}
      data-testid="equity-curve-chart"
    />
  );
}

export default EquityCurveChart;
