import assert from "node:assert/strict";
import { test } from "node:test";

import { hostActions } from "./pr-host-action-model.ts";

const kinds = (state: Parameters<typeof hostActions>[0]) =>
  hostActions(state, 7).map((each) => each.kind);

test("open pull requests update and approve; merged ones delete and revert", () => {
  assert.deepEqual(kinds("open"), ["update_branch", "approve_workflows"]);
  assert.deepEqual(kinds("draft"), ["update_branch", "approve_workflows"]);
  assert.deepEqual(kinds("merged"), ["delete_branch", "revert"]);
  assert.deepEqual(kinds("closed"), []);
});

test("only delete and revert ask before sending", () => {
  const asks = [...hostActions("open", 7), ...hostActions("merged", 7)]
    .filter((each) => each.confirm !== null)
    .map((each) => each.kind);

  assert.deepEqual(asks, ["delete_branch", "revert"]);
});
