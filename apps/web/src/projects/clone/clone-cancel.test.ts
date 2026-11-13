import assert from "node:assert/strict";
import { test } from "node:test";

import { cancelProblem } from "./clone-cancel.ts";

test("a stopped clone shows nothing", () => {
  assert.equal(cancelProblem({ kind: "ok", status: 204, value: null }, "Mac"), null);
});

test("a refused or lost cancel is shown", () => {
  const limited = cancelProblem(
    {
      kind: "rejected",
      status: 429,
      error: { environment_id: null, error: "rate_limited", message: "slow down" },
      retryAfterMs: null,
    },
    "Mac",
  );
  const lost = cancelProblem({ kind: "unknown", reason: "offline" }, "Mac");

  assert.match(limited ?? "", /^Could not cancel\./);
  assert.match(lost ?? "", /^Could not cancel\./);
});
