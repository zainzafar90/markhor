import assert from "node:assert/strict";
import { test } from "node:test";

import { planElapsed, planRing, stepRing } from "./plan-card-model.ts";

const summary = (done: number, total: number) => ({
  total,
  done,
  current: done < total ? done : null,
  finished: total > 0 && done === total,
});

test("steps map to done, half-filled working and idle rings", () => {
  assert.deepEqual(stepRing("completed"), { status: "done", progress: null });
  assert.deepEqual(stepRing("in_progress"), { status: "working", progress: 0.5 });
  assert.deepEqual(stepRing("pending"), { status: "idle", progress: null });
});

test("the header ring fills with steps done while live", () => {
  assert.deepEqual(planRing(summary(2, 8), true), { status: "working", progress: 0.25 });
  assert.equal(planRing(summary(2, 8), false).status, "idle");
  assert.equal(planRing(summary(8, 8), false).status, "done");
});

test("elapsed reads as minutes and seconds", () => {
  assert.equal(planElapsed(1_000, 1_000 + 95_000), "1m 35s");
});
