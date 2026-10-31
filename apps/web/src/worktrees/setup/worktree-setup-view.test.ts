import assert from "node:assert/strict";
import { test } from "node:test";

import type { SetupStep } from "../../contract/git/worktree-edit-contract.ts";
import { setupVisible } from "./worktree-setup-view.ts";

test("setup read errors stay visible without steps or a create notice", () => {
  assert.equal(setupVisible([], null, new Error("offline")), true);
  assert.equal(setupVisible([], null, null), false);
});

test("cached setup stages and create notices stay visible", () => {
  const steps: SetupStep[] = [{ stage: "script", status: "running", detail: null }];

  assert.equal(setupVisible(steps, null, new Error("offline")), true);
  assert.equal(setupVisible(steps, null, null), true);
  assert.equal(setupVisible([], "Fetch fell back", null), true);
});
