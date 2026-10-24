import { mean, percentile } from "../../bench/src/bench-stats.ts";
import { BASELINES, type ArmId } from "./arm-spec.ts";
import type { PlanSpec } from "./plan-spec.ts";
import type { PriceTable } from "./prices.ts";
import { compare, type Comparison } from "./report-compare.ts";
import { finalAttempts, toRow, type RunRow } from "./report-row.ts";
import type { StoredRun } from "./run-store.ts";

export type ArmRow = {
  arm: ArmId;
  graded: number;
  accepted: number;
  infraFailed: number;
  capped: number;
  medianActiveMin: number | null;
  medianFirstTextS: number | null;
  costUsd: number | null;
  costLowerBoundUsd: number;
  costPerAcceptedUsd: number | null;
  unknownUsageRuns: number;
  legacyUsageRuns: number;
  meanTurns: number | null;
  approvals: number;
  questions: number;
};

export type Report = {
  plan: string;
  seed: number;
  priceDate: string;
  latestUpdate: string | null;
  runs: RunRow[];
  arms: ArmRow[];
  comparisons: Comparison[];
};

function medianOf(values: (number | null)[], scale: number): number | null {
  const known = values.filter((value) => value !== null);

  return known.length === 0 ? null : percentile(known, 0.5) / scale;
}

function sumKnown(values: (number | null)[]): number | null {
  return values.some((value) => value === null)
    ? null
    : values.reduce<number>((a, b) => a + (b ?? 0), 0);
}

function armRow(arm: ArmId, rows: RunRow[]): ArmRow {
  const graded = rows.filter((row) => row.arm === arm && row.accepted !== null);
  const accepted = graded.filter((row) => row.accepted).length;
  const costUsd = sumKnown(graded.map((row) => row.metrics.costUsd));

  return {
    arm,
    graded: graded.length,
    accepted,
    infraFailed: rows.filter((row) => row.arm === arm && row.stage === "infra_failed").length,
    capped: graded.filter((row) => row.capped).length,
    medianActiveMin: medianOf(
      graded.map((row) => row.metrics.activeMs),
      60_000,
    ),
    medianFirstTextS: medianOf(
      graded.map((row) => row.metrics.firstTextMs),
      1_000,
    ),
    costUsd,
    costLowerBoundUsd: graded.reduce((sum, row) => sum + row.metrics.costLowerBoundUsd, 0),
    costPerAcceptedUsd: costUsd === null || accepted === 0 ? null : costUsd / accepted,
    unknownUsageRuns: graded.reduce((sum, row) => sum + row.metrics.unknownUsageRuns, 0),
    legacyUsageRuns: graded.reduce((sum, row) => sum + row.metrics.legacyUsageRuns, 0),
    meanTurns: graded.length === 0 ? null : mean(graded.map((row) => row.metrics.turns)),
    approvals: graded.reduce((sum, row) => sum + row.metrics.approvals, 0),
    questions: graded.reduce((sum, row) => sum + row.metrics.questions, 0),
  };
}

/* a pure function of the stored runs */
export function buildReport(plan: PlanSpec, stored: StoredRun[], prices: PriceTable): Report {
  const rows = finalAttempts(stored)
    .map((run) => toRow(run, prices))
    .toSorted((a, b) =>
      `${a.task}|${a.arm}|${a.repeat}`.localeCompare(`${b.task}|${b.arm}|${b.repeat}`),
    );
  const updates = stored.map((run) => run.state.updatedAt).toSorted();
  const comparisons = plan.arms.flatMap((arm) =>
    BASELINES.filter((baseline) => baseline !== arm && plan.arms.includes(baseline)).map(
      (baseline) => compare(arm, baseline, rows, plan),
    ),
  );

  return {
    plan: plan.name,
    seed: plan.seed,
    priceDate: prices.date,
    latestUpdate: updates.at(-1) ?? null,
    runs: rows,
    arms: plan.arms.map((arm) => armRow(arm, rows)),
    comparisons,
  };
}
