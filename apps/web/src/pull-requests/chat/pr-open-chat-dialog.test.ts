import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrHeader } from "../../contract/git/pull-request-detail-contract.ts";
import { openChatPlan } from "./pr-open-chat-dialog-model.ts";

function header(state: PrHeader["state"]): PrHeader {
  return { number: 12, state, head_branch: "fix/a", base_branch: "main" } as PrHeader;
}

test("an open pull request has no closed note", () => {
  const plan = openChatPlan(header("open"));

  assert.equal(plan.title, "Open #12 in a worktree");
  assert.equal(plan.note, null);
  assert.ok(plan.facts[0]?.includes("fix/a"));
});

test("a merged pull request says so", () => {
  assert.ok(openChatPlan(header("merged")).note?.includes("merged"));
});
