import assert from "node:assert/strict";
import { test } from "node:test";

import type { ArmId } from "./arm-spec.ts";
import type { PlanSpec } from "./plan-spec.ts";
import { compare } from "./report-compare.ts";
import type { RunRow } from "./report-row.ts";
import { NO_USAGE } from "./usage-shape.ts";

const PLAN: PlanSpec = {
  name: "p",
  seed: 1,
  repeats: 1,
  concurrency: 1,
  capMinutes: 45,
  maxInfraReruns: 2,
  bootstrapSamples: 1_000,
  arms: ["single-claude", "handoff", "review"],
  tasks: [],
  pins: {},
};

function row(
  arm: ArmId,
  task: string,
  accepted: boolean,
  cost: number | null,
  minutes: number,
): RunRow {
  return {
    runId: `${arm}-${task}`,
    task,
    arm,
    repeat: 0,
    attempt: 0,
    stage: "graded",
    accepted,
    rejectReason: accepted ? null : "tests_failed",
    infraError: null,
    capped: false,
    reviewMode: null,
    subagentsAccepted: [true],
    metrics: {
      turns: 1,
      approvals: 0,
      questions: 0,
      activeMs: minutes * 60_000,
      spanMs: minutes * 60_000,
      firstTextMs: 1_000,
      usage: NO_USAGE,
      unknownUsageRuns: 0,
      legacyUsageRuns: 0,
      costUsd: cost,
      costLowerBoundUsd: cost ?? 0,
      models: ["m"],
    },
  };
}

const TASKS = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];

function cell(arm: ArmId, cost: number, minutes: number, accepted = true): RunRow[] {
  return TASKS.map((task) => row(arm, task, accepted, cost, minutes));
}

test("an arm that is neither cheaper nor faster is stopped", () => {
  const rows = [...cell("single-claude", 1, 10), ...cell("handoff", 2, 10)];
  const result = compare("handoff", "single-claude", rows, PLAN);

  assert.equal(result.verdict, "stop");
  assert.equal(result.costPerAccepted?.estimate, 2);
  assert.equal(result.margin, "not proven");
});

test("a clearly cheaper arm continues and shows the cost margin, but is never promoted", () => {
  const rows = [...cell("single-claude", 1, 10), ...cell("handoff", 0.5, 10)];
  const result = compare("handoff", "single-claude", rows, PLAN);

  assert.equal(result.verdict, "continue");
  assert.equal(result.quality, "no loss proven");
  assert.equal(result.margin, "cost route proven");
  assert.match(result.why, /never promotes/);
});

test("failed runs' cost counts against cost per accepted change", () => {
  const rows = [
    row("single-claude", "a", true, 1, 10),
    row("single-claude", "b", true, 1, 10),
    row("handoff", "a", true, 1, 10),
    row("handoff", "b", false, 1, 10),
  ];
  const result = compare("handoff", "single-claude", rows, PLAN);

  assert.equal(result.costPerAccepted?.estimate, 2);
  assert.equal(result.spend?.estimate, 1);
  assert.equal(result.acceptedDelta?.estimate, -0.5);
  assert.equal(result.quality, "not proven");
});

test("a possible quality loss is never reported as proven", () => {
  const rows = [
    ...cell("single-claude", 1, 10),
    ...cell("handoff", 0.5, 10).map((item, index) => ({ ...item, accepted: index !== 0 })),
  ];
  const result = compare("handoff", "single-claude", rows, PLAN);

  assert.ok(result.acceptedDelta !== null && result.acceptedDelta.low < 0);
  assert.equal(result.quality, "not proven");
  assert.equal(result.margin, "not proven");
});

test("review is descriptive only", () => {
  const rows = [...cell("single-claude", 1, 10), ...cell("review", 5, 30)];

  assert.equal(compare("review", "single-claude", rows, PLAN).verdict, "descriptive only");
});

test("unknown cost gives no verdict", () => {
  const rows = [
    ...cell("single-claude", 1, 10),
    ...TASKS.map((task) => row("handoff", task, true, null, 10)),
  ];
  const result = compare("handoff", "single-claude", rows, PLAN);

  assert.equal(result.verdict, "no verdict");
  assert.equal(result.costUnknownPairs, 10);
});
