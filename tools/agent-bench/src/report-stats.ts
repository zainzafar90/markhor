import { mean, percentile } from "../../bench/src/bench-stats.ts";

export type Interval = {
  estimate: number;
  low: number;
  high: number;
  tasks: number;
  items: number;
  droppedSamples: number;
};

/* mulberry32: small, seeded, reproducible */
export function seededRandom(seed: number): () => number {
  let state = seed >>> 0;

  return () => {
    state = (state + 0x6d2b79f5) >>> 0;

    let value = state;

    value = Math.imul(value ^ (value >>> 15), value | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);

    return ((value ^ (value >>> 14)) >>> 0) / 4_294_967_296;
  };
}

/* resamples whole tasks; repeats stay together */
export function bootstrapTasks<T>(
  byTask: Map<string, T[]>,
  statistic: (items: T[]) => number,
  samples: number,
  seed: number,
): Interval | null {
  const clusters = [...byTask.entries()].toSorted(([left], [right]) => left.localeCompare(right));
  const all = clusters.flatMap(([, items]) => items);
  const estimate = all.length === 0 ? Number.NaN : statistic(all);

  if (Number.isNaN(estimate)) {
    return null;
  }

  const random = seededRandom(seed);
  const values: number[] = [];

  for (let sample = 0; sample < samples; sample += 1) {
    const drawn: T[] = [];

    for (let index = 0; index < clusters.length; index += 1) {
      drawn.push(...(clusters[Math.floor(random() * clusters.length)]?.[1] ?? []));
    }

    const value = statistic(drawn);

    if (!Number.isNaN(value)) {
      values.push(value);
    }
  }

  return {
    estimate,
    low: percentile(values, 0.025),
    high: percentile(values, 0.975),
    tasks: clusters.length,
    items: all.length,
    droppedSamples: samples - values.length,
  };
}

/* NaN when undefined; infinite when only the top is positive */
export function ratio(top: number, bottom: number): number {
  if (bottom === 0) {
    return top > 0 ? Number.POSITIVE_INFINITY : Number.NaN;
  }

  return top / bottom;
}

export type Pair = { arm: number; baseline: number };

/* secondary view: geometric mean of per-pair ratios */
export function geometricMeanRatio(pairs: Pair[]): number {
  const logs = pairs
    .filter((pair) => pair.arm > 0 && pair.baseline > 0)
    .map((pair) => Math.log(pair.arm / pair.baseline));

  return logs.length === 0 ? Number.NaN : Math.exp(mean(logs));
}
