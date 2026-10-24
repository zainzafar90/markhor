import assert from "node:assert/strict";
import { test } from "node:test";

import type { ErrorCode } from "../contract/reply-contract.ts";
import { workspaceErrorCopy, type Failure } from "./workspace-error-copy.ts";

function rejected(error: ErrorCode, message = "server text"): Failure {
  return {
    kind: "rejected",
    status: 422,
    error: { environment_id: null, error, message },
    retryAfterMs: null,
  };
}

const MAC = { envLabel: "mac", baseBranch: "main" };

test("publish refusals read plainly and name where to fix them", () => {
  assert.match(workspaceErrorCopy(rejected("gh_missing"), MAC), /isn't installed on mac/);
  assert.match(workspaceErrorCopy(rejected("gh_logged_out"), MAC), /gh auth login there/);
  assert.equal(
    workspaceErrorCopy(rejected("no_changes"), MAC),
    "Nothing to commit, and nothing ahead of main.",
  );
  assert.match(workspaceErrorCopy(rejected("push_rejected"), MAC), /^The push was rejected/);
  assert.match(workspaceErrorCopy(rejected("git_timeout"), MAC), /outcome is unknown/);
});

test("server detail shows only where it helps", () => {
  assert.equal(
    workspaceErrorCopy(rejected("git_failed", "fatal: bad ref"), MAC),
    "Git failed: fatal: bad ref",
  );
  assert.equal(
    workspaceErrorCopy(rejected("invalid", "name is empty"), MAC),
    "That wasn't accepted: name is empty.",
  );
  assert.doesNotMatch(workspaceErrorCopy(rejected("gh_missing", "secret detail"), MAC), /secret/);
  assert.equal(workspaceErrorCopy(rejected("approval_resolved", "x"), MAC), "approval_resolved: x");
});

test("a lost reply is unknown, not a failure", () => {
  const copy = workspaceErrorCopy({ kind: "unknown", reason: "request timed out" }, MAC);

  assert.match(copy, /No reply from mac \(request timed out\)/);
  assert.match(copy, /may have gone through/);
});
