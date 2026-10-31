import assert from "node:assert/strict";
import { test } from "node:test";

import type { GitMergeOptions } from "../contract/git/git-action-contract.ts";
import { mergeLabel, shownMethod } from "./merge-method.ts";

const OPTIONS: GitMergeOptions = { allowed: ["squash", "rebase"], default: "squash" };

test("the button shows the server default until the user picks", () => {
  assert.equal(shownMethod(OPTIONS, null), "squash");
});

test("a pick the repo still allows wins over the default", () => {
  assert.equal(shownMethod(OPTIONS, "rebase"), "rebase");
});

test("a pick the repo stopped allowing falls back to the default", () => {
  assert.equal(shownMethod(OPTIONS, "merge"), "squash");
});

test("each method reads as its GitHub button", () => {
  assert.equal(mergeLabel("squash"), "Squash and merge");
  assert.equal(mergeLabel("merge"), "Create merge commit");
  assert.equal(mergeLabel("rebase"), "Rebase and merge");
});
