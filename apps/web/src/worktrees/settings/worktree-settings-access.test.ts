import assert from "node:assert/strict";
import { test } from "node:test";

import { canEditWorktreeSettings } from "./worktree-settings-access.ts";

test("only confirmed owner devices can edit worktree settings", () => {
  assert.equal(canEditWorktreeSettings(undefined), false);
  assert.equal(canEditWorktreeSettings({ can_manage: false }), false);
  assert.equal(canEditWorktreeSettings({ can_manage: true }), true);
});
