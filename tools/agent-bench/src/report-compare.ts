import type { ArmId } from "./arm-spec.ts";
import type { PlanSpec } from "./plan-spec.ts";
import {
  acceptedDelta,
  byTask,
  costKnown,
  costPerAcceptedRatio,
  logCostRatio,
  logTimeRatio,
  matchPairs,
  spendRatio,
  timeKnown,
  timeRatio,
  type PairItem,
} from "./report-paired.ts";
import type { RunRow } from "./report-row.ts";
import { bootstrapTasks, type Interval } from "./report-stats.ts";

export type Verdict = "stop" | "continue" | "descriptive only" | "no verdict";

export type Comparison = {
  arm: ArmId;
  baseline: ArmId;
  pairs: number;
  costUnknownPairs: number;
  costPerAccepted: Interval | null;
  spend: Interval | null;
  time: Interval | null;
  acceptedDelta: Interval | null;
  logCost: Interval | null;
  logTime: Interval | null;
  quality: "no loss proven" | "not proven";
  margin: "cost route proven" | "time route proven" | "not proven";
  verdict: Verdict;
  why: string;
};

export const STOP_COST = 0.95;
export const STOP_TIME = 0.85;
export const PROMOTE_RATIO = 0.7;
export const PROMOTE_SPEND = 1.25;

function marginFor(
  cost: Interval | null,
  time: Interval | null,
  spend: Interval | null,
  qualityProven: boolean,
): Comparison["margin"] {
  if (qualityProven && cost !== null && cost.high <= PROMOTE_RATIO) {
    return "cost route proven";
  }

  const timeRoute = time !== null && time.high <= PROMOTE_RATIO;

  if (qualityProven && timeRoute && spend !== null && spend.high <= PROMOTE_SPEND) {
    return "time route proven";
  }

  return "not proven";
}

/* the pilot only kills; it never promotes */
function verdictFor(arm: ArmId, cost: Interval | null, time: Interval | null): [Verdict, string] {
  if (arm === "review") {
    return ["descriptive only", "review cannot be judged from a 10-task pilot"];
  }

  if (time === null) {
    return ["no verdict", "no paired active times"];
  }

  if (cost === null) {
    return ["no verdict", "cost per accepted change is unknown for every pair"];
  }

  if (cost.estimate > STOP_COST && time.estimate > STOP_TIME) {
    return [
      "stop",
      `cost per accepted ratio ${cost.estimate.toFixed(2)} > ${STOP_COST} and time ratio ` +
        `${time.estimate.toFixed(2)} > ${STOP_TIME}`,
    ];
  }

  return ["continue", "not stopped by the pilot rule; the pilot never promotes"];
}

function interval(
  items: PairItem[],
  statistic: (items: PairItem[]) => number,
  plan: PlanSpec,
  offset: number,
): Interval | null {
  return bootstrapTasks(byTask(items), statistic, plan.bootstrapSamples, plan.seed + offset);
}

export function compare(arm: ArmId, baseline: ArmId, rows: RunRow[], plan: PlanSpec): Comparison {
  const pairs = matchPairs(rows, arm, baseline);
  const priced = pairs.filter(costKnown);
  const timed = pairs.filter(timeKnown);
  const costPerAccepted = interval(priced, costPerAcceptedRatio, plan, 0);
  const spend = interval(priced, spendRatio, plan, 1);
  const time = interval(timed, timeRatio, plan, 2);
  const delta = interval(pairs, acceptedDelta, plan, 3);
  const qualityProven = delta !== null && delta.low >= 0;
  const [verdict, why] = verdictFor(arm, costPerAccepted, time);

  return {
    arm,
    baseline,
    pairs: pairs.length,
    costUnknownPairs: pairs.length - priced.length,
    costPerAccepted,
    spend,
    time,
    acceptedDelta: delta,
    logCost: interval(priced, logCostRatio, plan, 4),
    logTime: interval(timed, logTimeRatio, plan, 5),
    quality: qualityProven ? "no loss proven" : "not proven",
    margin: marginFor(costPerAccepted, time, spend, qualityProven),
    verdict,
    why,
  };
}
