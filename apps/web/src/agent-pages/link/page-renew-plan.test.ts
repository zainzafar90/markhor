import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/api-result.ts";
import type { ErrorReply } from "../../contract/conversation/reply-contract.ts";
import { RENEW_LEAD_MS, grantHitCap, planRenewal, remintDelayMs } from "./page-renew-plan.ts";

const DEADLINE = 600_000;

function plan(nowMs: number, visible = true, atCap = false): ReturnType<typeof planRenewal> {
  return planRenewal({ nowMs, deadlineMs: DEADLINE, visible, atCap });
}

function refused(error: ErrorReply["error"], retryAfterMs: number | null): ApiResult<number> {
  return {
    kind: "rejected",
    status: 429,
    error: { error, message: "x", environment_id: null },
    retryAfterMs,
  };
}

test("a hidden tab never renews", () => {
  assert.deepEqual(plan(0, false), { kind: "idle" });
  assert.deepEqual(plan(DEADLINE + 1, false), { kind: "idle" });
});

test("a fresh link waits until two minutes before the end", () => {
  assert.deepEqual(plan(0), {
    kind: "wait",
    ms: DEADLINE - RENEW_LEAD_MS,
  });
});

test("inside the lead window the link renews at once", () => {
  assert.deepEqual(plan(DEADLINE - RENEW_LEAD_MS), { kind: "renew" });
  assert.deepEqual(plan(DEADLINE - 1), { kind: "renew" });
});

test("an expired link while visible is minted again", () => {
  assert.deepEqual(plan(DEADLINE), { kind: "remint" });
  assert.deepEqual(plan(DEADLINE, true, true), { kind: "remint" });
});

test("a grant inside the lead stops renewals until the link ends", () => {
  assert.equal(grantHitCap(120), true);
  assert.equal(grantHitCap(1), true);
  assert.equal(grantHitCap(0), true);
  assert.equal(grantHitCap(121), false);
  assert.equal(grantHitCap(600), false);
  assert.deepEqual(plan(DEADLINE - RENEW_LEAD_MS, true, true), {
    kind: "wait",
    ms: RENEW_LEAD_MS,
  });
  assert.deepEqual(plan(DEADLINE - 1, true, true), { kind: "wait", ms: 1 });
});

test("only a rate-limited mint waits, using the server's hint first", () => {
  assert.equal(remintDelayMs(refused("rate_limited", 4_000), 0), 4_000);
  assert.equal(remintDelayMs(refused("rate_limited", null), 0), 15_000);
  assert.equal(remintDelayMs(refused("rate_limited", null), 1), 30_000);
  assert.equal(remintDelayMs(refused("rate_limited", null), 5), 30_000);
  assert.equal(remintDelayMs(refused("not_found", null), 0), null);
  assert.equal(remintDelayMs({ kind: "unknown", reason: "offline" }, 0), null);
  assert.equal(remintDelayMs({ kind: "ok", status: 200, value: 1 }, 0), null);
});
