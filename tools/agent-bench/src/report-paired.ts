import type { ArmId } from "./arm-spec.ts";
import type { RunRow } from "./report-row.ts";
import { geometricMeanRatio, ratio } from "./report-stats.ts";

export type Outcome = { cost: number | null; accepted: number; activeMs: number | null };

export type PairItem = { task: string; arm: Outcome; baseline: Outcome };

function outcome(row: RunRow): Outcome {
  return {
    cost: row.metrics.costUsd,
    accepted: row.accepted ? 1 : 0,
    activeMs: row.metrics.activeMs,
  };
}

/* graded runs of both arms, same task and repeat */
export function matchPairs(rows: RunRow[], arm: ArmId, baseline: ArmId): PairItem[] {
  const graded = rows.filter((row) => row.accepted !== null);
  const base = new Map(
    graded.filter((row) => row.arm === baseline).map((row) => [`${row.task}|${row.repeat}`, row]),
  );

  return graded
    .filter((row) => row.arm === arm)
    .flatMap((row) => {
      const other = base.get(`${row.task}|${row.repeat}`);

      return other === undefined
        ? []
        : [{ task: row.task, arm: outcome(row), baseline: outcome(other) }];
    });
}

export function byTask(items: PairItem[]): Map<string, PairItem[]> {
  const clusters = new Map<string, PairItem[]>();

  for (const item of items) {
    clusters.set(item.task, [...(clusters.get(item.task) ?? []), item]);
  }

  return clusters;
}

function sum(items: PairItem[], pick: (item: PairItem) => number | null): number {
  return items.reduce((total, item) => total + (pick(item) ?? 0), 0);
}

export function costKnown(item: PairItem): boolean {
  return item.arm.cost !== null && item.baseline.cost !== null;
}

export function timeKnown(item: PairItem): boolean {
  return item.arm.activeMs !== null && item.baseline.activeMs !== null;
}

/* ratio of sums, failed runs' cost included */
export function costPerAcceptedRatio(items: PairItem[]): number {
  const arm = ratio(
    sum(items, (item) => item.arm.cost),
    sum(items, (item) => item.arm.accepted),
  );
  const baseline = ratio(
    sum(items, (item) => item.baseline.cost),
    sum(items, (item) => item.baseline.accepted),
  );

  if (arm === Number.POSITIVE_INFINITY && baseline === Number.POSITIVE_INFINITY) {
    return Number.NaN;
  }

  return ratio(arm, baseline);
}

export function spendRatio(items: PairItem[]): number {
  return ratio(
    sum(items, (item) => item.arm.cost),
    sum(items, (item) => item.baseline.cost),
  );
}

export function timeRatio(items: PairItem[]): number {
  return ratio(
    sum(items, (item) => item.arm.activeMs),
    sum(items, (item) => item.baseline.activeMs),
  );
}

export function acceptedDelta(items: PairItem[]): number {
  if (items.length === 0) {
    return Number.NaN;
  }

  return (
    (sum(items, (item) => item.arm.accepted) - sum(items, (item) => item.baseline.accepted)) /
    items.length
  );
}

export function logCostRatio(items: PairItem[]): number {
  return geometricMeanRatio(
    items.map((item) => ({ arm: item.arm.cost ?? 0, baseline: item.baseline.cost ?? 0 })),
  );
}

export function logTimeRatio(items: PairItem[]): number {
  return geometricMeanRatio(
    items.map((item) => ({ arm: item.arm.activeMs ?? 0, baseline: item.baseline.activeMs ?? 0 })),
  );
}
