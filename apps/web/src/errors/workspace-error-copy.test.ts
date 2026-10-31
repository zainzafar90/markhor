import assert from "node:assert/strict";
import { test } from "node:test";

import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { serverTextCopy, workspaceErrorCopy, type Failure } from "./workspace-error-copy.ts";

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
  assert.equal(workspaceErrorCopy(rejected("approval_resolved", "x"), MAC), "X.");
});

test("a lost reply is unknown, not a failure", () => {
  const copy = workspaceErrorCopy({ kind: "unknown", reason: "request timed out" }, MAC);

  assert.equal(copy, "No reply from mac. It may have gone through; check before trying again.");
  assert.doesNotMatch(copy, /timed out/);
});

test("a reply that made no sense says so, and may still have gone through", () => {
  const copy = workspaceErrorCopy(
    { kind: "unknown", reason: "HTTP 200 with invalid body (id: not a string)", unreadable: true },
    MAC,
  );

  assert.equal(
    copy,
    "Mac sent a reply this app couldn't read. It may have gone through; check before trying again.",
  );
  assert.doesNotMatch(copy, /HTTP|invalid body|not a string/);
});

const copy = (code: ErrorCode, text = "x") => workspaceErrorCopy(rejected(code, text), MAC);

test("the new git classes read as fixed sentences, never raw output", () => {
  assert.match(copy("git_auth_failed", "ghp_x"), /refused for credentials on mac/);
  assert.doesNotMatch(copy("git_auth_failed", "ghp_x"), /ghp_x/);
  assert.match(copy("hook_failed", "lint"), /^A git hook stopped this/);
  assert.match(copy("git_identity_missing"), /user name or email on mac/);
  assert.equal(copy("detached_head"), "HEAD is detached. Switch to a branch first.");
  assert.match(copy("behind_upstream"), /Pull or rebase first/);
  assert.equal(copy("confirm_required", "Continue?"), "Continue?");
});

test("a server-text call keeps the server's sentence and fixes generic refusals", () => {
  const run = rejected("run_active", "2 chats are running Claude; wait for them");
  const inUse = rejected("account_in_use", "4 chats use Work; archive them first");

  assert.equal(serverTextCopy(run, MAC), "2 chats are running Claude; wait for them.");
  assert.equal(serverTextCopy(inUse, MAC), "4 chats use Work; archive them first.");
  assert.match(serverTextCopy(rejected("unauthorized", "x"), MAC), /Pair it again/);
  assert.match(serverTextCopy(rejected("rate_limited", "x"), MAC), /Too many requests/);
  assert.match(
    serverTextCopy({ kind: "unknown", reason: "timed out" }, MAC),
    /^No reply from mac\./,
  );
});
