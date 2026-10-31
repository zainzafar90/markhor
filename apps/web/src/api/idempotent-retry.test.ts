import assert from "node:assert/strict";
import { test } from "node:test";

import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { retryIdempotent } from "./idempotent-retry.ts";
import type { ApiResult } from "./markhor-api.ts";

const NO_WAIT = (): Promise<void> => Promise.resolve();

function rejected(
  status: number,
  error: ErrorCode,
  retryAfterMs: number | null = null,
): ApiResult<never> {
  return {
    kind: "rejected",
    status,
    error: { environment_id: null, error, message: error },
    retryAfterMs,
  };
}

test("a rate limit retries with the server's wait, then succeeds", async () => {
  const replies: ApiResult<string>[] = [
    rejected(429, "rate_limited", 250),
    { kind: "ok", status: 200, value: "made" },
  ];
  const waits: number[] = [];

  const outcome = await retryIdempotent(
    async () => replies.shift() ?? { kind: "unknown", reason: "empty" },
    (ms) => {
      waits.push(ms);
      return NO_WAIT();
    },
  );

  assert.deepEqual(outcome, { kind: "ok", value: "made" });
  assert.deepEqual(waits, [250]);
});

test("a 401 stops at once", async () => {
  let calls = 0;
  const outcome = await retryIdempotent(async () => {
    calls += 1;
    return rejected(401, "unauthorized");
  }, NO_WAIT);

  assert.deepEqual(outcome, { kind: "unauthorized" });
  assert.equal(calls, 1);
});

test("a definite rejection is not retried", async () => {
  let calls = 0;
  const outcome = await retryIdempotent(async () => {
    calls += 1;
    return rejected(422, "invalid");
  }, NO_WAIT);

  assert.equal(outcome.kind, "failed");
  assert.equal(calls, 1);
});

test("eight unknown outcomes end exhausted with the last failure", async () => {
  let calls = 0;
  const outcome = await retryIdempotent(async () => {
    calls += 1;
    return { kind: "unknown", reason: `try ${calls}` };
  }, NO_WAIT);

  assert.equal(calls, 8);
  assert.deepEqual(outcome, { kind: "exhausted", last: { kind: "unknown", reason: "try 8" } });
});
