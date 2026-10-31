import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { scheduleOutcome } from "./schedule-outcome.ts";

function rejected(error: ErrorCode, status: number, message = "no"): ApiResult<string> {
  return {
    kind: "rejected",
    status,
    error: { environment_id: null, error, message },
    retryAfterMs: null,
  };
}

test("an accepted write passes its value through", () => {
  const outcome = scheduleOutcome({ kind: "ok", status: 201, value: "task" }, () => {});

  assert.deepEqual(outcome, { kind: "ok", value: "task" });
});

test("settings_conflict means another device changed the task, so the form reloads", () => {
  const outcome = scheduleOutcome(rejected("settings_conflict", 409), () => {});

  assert.equal(outcome.kind, "conflict");
});

test("run_mismatch means the resume offer went stale", () => {
  assert.equal(scheduleOutcome(rejected("run_mismatch", 409), () => {}).kind, "stale");
});

test("an invalid request shows the server's own message", () => {
  const outcome = scheduleOutcome(rejected("invalid", 400, "name is too long"), () => {});

  assert.deepEqual(outcome, { kind: "invalid", message: "name is too long" });
});

test("a 401 ends the session and still reads as a failure", () => {
  let signed = 0;
  const outcome = scheduleOutcome(rejected("unauthorized", 401), () => {
    signed += 1;
  });

  assert.equal(signed, 1);
  assert.equal(outcome.kind, "failed");
});

test("a lost connection is a failure that says the write may not have landed", () => {
  const outcome = scheduleOutcome({ kind: "unknown", reason: "request timed out" }, () => {});

  assert.equal(outcome.kind, "failed");
  assert.match(
    outcome.kind === "failed" ? outcome.message : "",
    /^No clear reply, so the change may not have reached the server/,
  );
});
