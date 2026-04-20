import { describe, expect, test } from "vitest";
import { type Pt, lttb } from "../lttb";

describe("lttb — Largest-Triangle-Three-Buckets downsampler", () => {
  test("empty input returns empty", () => {
    expect(lttb([], 100)).toEqual([]);
  });

  test("single point returns that single point", () => {
    const single: Pt[] = [{ time: 1, value: 42 }];
    expect(lttb(single, 100)).toEqual(single);
  });

  test("input length <= target returns input unchanged (no-op)", () => {
    const series: Pt[] = Array.from({ length: 100 }, (_, i) => ({
      time: i,
      value: i * 2,
    }));
    const result = lttb(series, 100);
    expect(result).toHaveLength(100);
    expect(result).toEqual(series);
  });

  test("input length < target returns input unchanged", () => {
    const series: Pt[] = Array.from({ length: 50 }, (_, i) => ({
      time: i,
      value: i,
    }));
    const result = lttb(series, 200);
    expect(result).toHaveLength(50);
    expect(result).toEqual(series);
  });

  test("first and last points are always preserved", () => {
    const series: Pt[] = Array.from({ length: 1000 }, (_, i) => ({
      time: i,
      value: Math.sin(i / 50),
    }));
    const result = lttb(series, 100);
    expect(result).toHaveLength(100);
    expect(result[0]).toEqual(series[0]);
    expect(result[result.length - 1]).toEqual(series[series.length - 1]);
  });

  test("1000-point sine downsamples to 100 points; peak amplitude preserved within 5%", () => {
    // Build a sine wave with a known peak at 1.0 and trough at -1.0.
    const series: Pt[] = Array.from({ length: 1000 }, (_, i) => ({
      time: i,
      value: Math.sin((2 * Math.PI * i) / 200), // 5 full cycles over 1000 points
    }));
    const result = lttb(series, 100);
    expect(result).toHaveLength(100);

    const peak = Math.max(...result.map((p) => p.value));
    const trough = Math.min(...result.map((p) => p.value));
    // Peak should be within 5% of 1.0 (i.e. >= 0.95).
    expect(peak).toBeGreaterThanOrEqual(0.95);
    expect(trough).toBeLessThanOrEqual(-0.95);
  });

  test("output length matches target for non-trivial inputs", () => {
    const series: Pt[] = Array.from({ length: 5000 }, (_, i) => ({
      time: i,
      value: Math.cos(i / 30),
    }));
    expect(lttb(series, 500)).toHaveLength(500);
    expect(lttb(series, 250)).toHaveLength(250);
  });

  test("monotonic series stays monotonic-shaped after downsampling", () => {
    const series: Pt[] = Array.from({ length: 1000 }, (_, i) => ({
      time: i,
      value: i,
    }));
    const result = lttb(series, 50);
    // Should be monotonically increasing.
    for (let i = 1; i < result.length; i++) {
      expect(result[i]!.value).toBeGreaterThanOrEqual(result[i - 1]!.value);
    }
  });
});
