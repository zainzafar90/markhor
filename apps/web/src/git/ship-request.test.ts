import assert from "node:assert/strict";
import { test } from "node:test";

import { canBranchOff, doneLabel, withAnswer, type ShipRequest } from "./ship-request.ts";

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
    withAnswer({ action: "merge", body: { confirmed: false, method: "rebase" } }, "confirmed"),
    { action: "merge", body: { confirmed: true, method: "rebase" } },
  );
});

test("done labels say nothing to do when the server did nothing", () => {
  const nothing = { done: false, branch: null, prNumber: null };

  assert.equal(doneLabel("commit", nothing), "Nothing to commit.");
  assert.equal(doneLabel("push", nothing), "Nothing to push.");
  assert.equal(doneLabel("pr", { ...nothing, prNumber: 7 }), "PR #7 is already open.");
  assert.equal(doneLabel("pr", { done: true, branch: null, prNumber: 7 }), "Opened PR #7.");
});
