/**
 * Plan 01-04 — Largest-Triangle-Three-Buckets downsampler.
 *
 * Pure function. Reduces a long time series to `targetCount` points
 * while preserving perceptual shape (peaks, troughs, slope inflexions).
 * Source: Sveinn Steinarsson's 2013 master's thesis.
 *
 * Used by EquityCurveChart when an equity curve has more than ~500
 * points (per CONTEXT decision). Below the threshold, render unchanged.
 *
 * Invariants tested in __tests__/lttb.test.ts:
 *   - empty input returns empty
 *   - single point returns that single point
 *   - input length <= target returns input unchanged (no-op)
 *   - first/last points always preserved
 *   - 1000-point sine downsamples to 100 points; peak amplitude preserved within 5%
 */

export type Pt = { time: number; value: number };

/**
 * Downsample a series to `targetCount` points using
 * Largest-Triangle-Three-Buckets. If `series.length <= targetCount`,
 * returns the series unchanged.
 */
export function lttb(series: readonly Pt[], targetCount: number): Pt[] {
  if (series.length === 0) return [];
  if (targetCount >= series.length || targetCount < 3) {
    // Below 3 we can't do triangle math; just return the original (or
    // a copy). For targetCount >= length, the series is already small
    // enough.
    return series.slice();
  }

  const sampled: Pt[] = new Array(targetCount);
  const bucketSize = (series.length - 2) / (targetCount - 2);

  // Always include the first point.
  sampled[0] = series[0]!;
  let a = 0; // index of the previously selected point

  for (let i = 0; i < targetCount - 2; i++) {
    // Average of next bucket — used as the third triangle vertex.
    const avgRangeStart = Math.floor((i + 1) * bucketSize) + 1;
    let avgRangeEnd = Math.floor((i + 2) * bucketSize) + 1;
    avgRangeEnd = avgRangeEnd < series.length ? avgRangeEnd : series.length;

    let avgX = 0;
    let avgY = 0;
    const avgRangeLen = avgRangeEnd - avgRangeStart;
    for (let j = avgRangeStart; j < avgRangeEnd; j++) {
      const p = series[j]!;
      avgX += p.time;
      avgY += p.value;
    }
    avgX /= avgRangeLen;
    avgY /= avgRangeLen;

    // Current bucket — pick the point that maximises triangle area
    // with `a` (previous) and the next bucket's average.
    const rangeStart = Math.floor(i * bucketSize) + 1;
    const rangeEnd = Math.floor((i + 1) * bucketSize) + 1;

    const aPoint = series[a]!;
    const aX = aPoint.time;
    const aY = aPoint.value;

    let maxArea = -1;
    let nextA = rangeStart;
    for (let j = rangeStart; j < rangeEnd; j++) {
      const p = series[j]!;
      // Triangle area (×2, but constant doesn't change the argmax).
      const area = Math.abs((aX - avgX) * (p.value - aY) - (aX - p.time) * (avgY - aY));
      if (area > maxArea) {
        maxArea = area;
        nextA = j;
      }
    }
    sampled[i + 1] = series[nextA]!;
    a = nextA;
  }

  // Always include the last point.
  sampled[targetCount - 1] = series[series.length - 1]!;
  return sampled;
}

export default lttb;
