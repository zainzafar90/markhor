import type { ArmId } from "./arm-spec.ts";
import type { PriceTable } from "./prices.ts";
import { runMetrics, type RunMetrics } from "./run-metrics.ts";
import type { StoredRun } from "./run-store.ts";

export type RunRow = {
  runId: string;
  task: string;
  arm: ArmId;
  repeat: number;
  attempt: number;
  stage: string;
  accepted: boolean | null;
  rejectReason: string | null;
  infraError: string | null;
  capped: boolean;
  reviewMode: string | null;
  subagentsAccepted: (boolean | null)[];
  metrics: RunMetrics;
};

export function finalAttempts(runs: StoredRun[]): StoredRun[] {
  const latest = new Map<string, StoredRun>();

  for (const run of runs) {
    const key = `${run.state.task}|${run.state.arm}|${run.state.repeat}`;
    const known = latest.get(key);

    if (known === undefined || known.state.attempt < run.state.attempt) {
      latest.set(key, run);
    }
  }

  return [...latest.values()];
}

export function toRow(run: StoredRun, prices: PriceTable): RunRow {
  const { state } = run;
  const grade = state.grade;

  return {
    runId: state.runId,
    task: state.task,
    arm: state.arm,
    repeat: state.repeat,
    attempt: state.attempt,
    stage: state.stage,
    accepted: grade === null ? null : grade.kind === "accepted",
    rejectReason: grade?.kind === "rejected" ? grade.reason : null,
    infraError: state.infraError,
    capped: state.chats.some((chat) => chat.turns.some((turn) => turn.capped)),
    reviewMode: state.reviewMode,
    subagentsAccepted: state.chats.map((chat) => chat.subagentsAccepted),
    metrics: runMetrics(Object.values(run.events), prices),
  };
}
