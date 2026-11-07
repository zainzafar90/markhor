import assert from "node:assert/strict";
import { test } from "node:test";

import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import type { GitBar } from "../git/use-git-status.ts";
import { nextShipStep } from "./next-ship-step.ts";

const PUSHED: Partial<GitStatusReply> = {
  upstream: "origin/work",
  ahead: 1,
  unpushed: 0,
  fetch: "done",
};
const PR: NonNullable<GitStatusReply["pr"]> = {
  number: 7,
  url: "https://example.test/pull/7",
  state: "open",
  checks: null,
  head: null,
};

function status(patch: Partial<GitStatusReply>): GitStatusReply {
  return {
    environment_id: "e",
    conversation_id: "c",
    folder: "/f",
    branch: "work",
    base_branch: "main",
    default_branch: "main",
    detached: false,
    no_commits: false,
    remote: "origin",
    upstream: null,
    ahead: null,
    behind: null,
    uncommitted: 0,
    unpushed: 0,
    files: [],
    files_truncated: false,
    pr: null,
    pr_unavailable: null,
    fetch: "not_run",
    ...patch,
  };
}

function bar(patch: Partial<GitStatusReply> | null): GitBar {
  return {
    status: patch === null ? null : status(patch),
    error: null,
    updatedAt: 0,
    loading: false,
  };
}

test("uncommitted changes come first", () => {
  assert.deepEqual(nextShipStep(bar({ uncommitted: 2, unpushed: 1 })), { kind: "commit" });
});

test("a clean branch with commits to push pushes", () => {
  assert.deepEqual(nextShipStep(bar({ unpushed: 2, upstream: "origin/work" })), { kind: "push" });
  assert.deepEqual(nextShipStep(bar({ upstream: null, ahead: 3 })), { kind: "push" });
});

test("pushed without a pull request creates one", () => {
  assert.deepEqual(nextShipStep(bar(PUSHED)), { kind: "create_pr" });
});

test("an open pull request opens it", () => {
  assert.deepEqual(nextShipStep(bar({ ...PUSHED, pr: PR })), { kind: "open_pr", number: 7 });
});

test("nothing to do gives no step", () => {
  assert.equal(nextShipStep(bar({ ...PUSHED, pr: { ...PR, state: "merged" } })), null);
  assert.equal(nextShipStep(bar({ ...PUSHED, branch: "main" })), null);
  assert.equal(nextShipStep(bar({ remote: null })), null);
  assert.equal(nextShipStep(bar(null)), null);
});

test("an unread pull request never flips the step", () => {
  assert.equal(nextShipStep(bar({ ...PUSHED, fetch: "not_run" })), null);
  assert.deepEqual(nextShipStep(bar({ ...PUSHED, fetch: "not_run", pr: PR })), {
    kind: "open_pr",
    number: 7,
  });
});

test("detached, empty and gh-less repositories offer no guess", () => {
  assert.equal(nextShipStep(bar({ detached: true, uncommitted: 1 })), null);
  assert.equal(nextShipStep(bar({ no_commits: true, uncommitted: 1 })), null);
  assert.equal(nextShipStep(bar({ ...PUSHED, pr_unavailable: "gh_missing" })), null);
});
