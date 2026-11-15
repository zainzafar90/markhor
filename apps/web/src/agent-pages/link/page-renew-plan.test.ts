import assert from "node:assert/strict";
import { test } from "node:test";

import { RENEW_LEAD_MS, planRenewal } from "./page-renew-plan.ts";

const DEADLINE = 600_000;

test("a hidden tab never renews", () => {
  assert.deepEqual(planRenewal(0, DEADLINE, false), { kind: "idle" });
  assert.deepEqual(planRenewal(DEADLINE + 1, DEADLINE, false), { kind: "idle" });
});

test("a fresh link waits until two minutes before the end", () => {
  assert.deepEqual(planRenewal(0, DEADLINE, true), {
    kind: "wait",
    ms: DEADLINE - RENEW_LEAD_MS,
  });
});

test("inside the lead window the link renews at once", () => {
  assert.deepEqual(planRenewal(DEADLINE - RENEW_LEAD_MS, DEADLINE, true), { kind: "renew" });
  assert.deepEqual(planRenewal(DEADLINE - 1, DEADLINE, true), { kind: "renew" });
});

test("an expired link while visible is minted again", () => {
  assert.deepEqual(planRenewal(DEADLINE, DEADLINE, true), { kind: "remint" });
});
