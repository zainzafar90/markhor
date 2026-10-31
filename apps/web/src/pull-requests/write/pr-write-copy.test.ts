import assert from "node:assert/strict";
import { test } from "node:test";

import type { ErrorCode } from "../../contract/conversation/reply-contract.ts";
import type { Failure } from "../../errors/workspace-error-copy.ts";
import { UNKNOWN_OUTCOME, writeFailure } from "./pr-write-copy.ts";

const CONTEXT = { envLabel: "the VPS" };

function rejected(error: ErrorCode): Failure {
  return {
    kind: "rejected",
    status: 400,
    retryAfterMs: null,
    error: { environment_id: "e", error, message: "m" },
  };
}

test("a lost reply says the outcome is unknown so the user checks before posting again", () => {
  const failure = writeFailure({ kind: "unknown", reason: "network error" }, CONTEXT);

  assert.deepEqual(failure, { kind: "failed", message: UNKNOWN_OUTCOME, unknown: true });
});

test("a gh timeout is an unknown outcome, not a clear failure", () => {
  assert.equal(writeFailure(rejected("gh_timeout"), CONTEXT).unknown, true);
});

test("a peer that never answered is an unknown outcome, never safe to retry", () => {
  const failure = writeFailure(rejected("peer_no_reply"), CONTEXT);

  assert.equal(failure.unknown, true);
  assert.equal(failure.message, UNKNOWN_OUTCOME);
});

test("a moved head is a clear failure that keeps the draft and names the cause", () => {
  const failure = writeFailure(rejected("pr_head_moved"), CONTEXT);

  assert.equal(failure.unknown, false);
  assert.match(failure.message, /new commits/);
});
