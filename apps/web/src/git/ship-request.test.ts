import assert from "node:assert/strict";
import { test } from "node:test";

import {
  canBranchOff,
  doneLabel,
  mergeBaseRequest,
  mergeRequest,
  runningLabel,
  withAnswer,
  type ShipRequest,
} from "./ship-request.ts";

const HEAD = "a".repeat(40);

const COMMIT: ShipRequest = {
  action: "commit",
  body: { message: "m", files: null, confirmed: false, branch_off: false },
};

test("answering a question sets only the asked flag and keeps the rest", () => {
  const yes = withAnswer(COMMIT, "confirmed");
  const off = withAnswer(COMMIT, "branch_off");

  assert.deepEqual(yes, { ...COMMIT, body: { ...COMMIT.body, confirmed: true } });
  assert.deepEqual(off, { ...COMMIT, body: { ...COMMIT.body, branch_off: true } });
});

test("merge and publish only confirm; only commit and push can branch off", () => {
  const publish: ShipRequest = { action: "publish", body: { message: null } };

  assert.deepEqual(withAnswer(publish, "confirmed"), {
    action: "publish",
    body: { message: null, confirmed: true },
  });
  assert.equal(canBranchOff(publish), false);
  assert.equal(canBranchOff(COMMIT), true);
  assert.deepEqual(
    withAnswer(
      {
        action: "merge",
        body: { confirmed: false, method: "rebase", checks: null, pr_number: 7, head: HEAD },
      },
      "confirmed",
    ),
    {
      action: "merge",
      body: { confirmed: true, method: "rebase", checks: null, pr_number: 7, head: HEAD },
    },
  );
});

test("a merge request carries the PR number, head and checks the bar showed", () => {
  const shown = { number: 7, url: "u", state: "open", checks: "pending", head: HEAD } as const;

  assert.deepEqual(mergeRequest(shown, "squash"), {
    action: "merge",
    body: { confirmed: false, method: "squash", checks: "pending", pr_number: 7, head: HEAD },
  });
});

test("no merge request is built for a PR whose head was never read", () => {
  const unread = { number: 7, url: "u", state: null, checks: null, head: null } as const;

  assert.equal(mergeRequest(unread, "squash"), null);
});

test("done labels say nothing to do when the server did nothing", () => {
  const nothing = { done: false, branch: null, prNumber: null };

  assert.equal(doneLabel("commit", nothing), "Nothing to commit.");
  assert.equal(doneLabel("push", nothing), "Nothing to push.");
  assert.equal(doneLabel("pr", { ...nothing, prNumber: 7 }), "PR #7 is already open.");
  assert.equal(doneLabel("pr", { done: true, branch: null, prNumber: 7 }), "Opened PR #7.");
});

test("a merge the host only queued reads queued, never merged", () => {
  const facts = { done: true, branch: null, prNumber: 7, queued: true };

  assert.equal(doneLabel("merge", facts), "Queued to merge PR #7.");
  assert.equal(doneLabel("merge", { ...facts, queued: false }), "Merged PR #7.");
});

test("a local merge names the base shown and has its own labels", () => {
  const request = mergeBaseRequest("main");

  assert.deepEqual(request, { action: "merge-base", body: { base: "main" } });
  assert.equal(runningLabel(request), "Merging into base…");
  assert.equal(
    doneLabel("merge-base", { done: true, branch: "f", prNumber: null }),
    "Merged into the base.",
  );
});
