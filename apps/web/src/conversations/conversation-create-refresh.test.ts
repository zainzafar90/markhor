import assert from "node:assert/strict";
import { test } from "node:test";

import { createRefresh } from "./conversation-create-refresh.ts";

test("creation refreshes only its project worktrees and chat reads", () => {
  const matches = createRefresh("mac", "project", "chat");
  const included = [
    ["env", "mac", "conversations"],
    ["env", "mac", "worktrees", "all"],
    ["env", "mac", "worktrees", "project"],
    ["env", "mac", "worktree-reusable", "project"],
    ["env", "mac", "worktree-bases", "project"],
    ["env", "mac", "worktree-setup", "chat"],
    ["env", "mac", "git-status", "chat"],
  ];
  const excluded = [
    ["env", "vps", "conversations"],
    ["env", "mac", "worktrees", "other-project"],
    ["env", "mac", "worktree-reusable", "other-project"],
    ["env", "mac", "worktree-bases", "other-project"],
    ["env", "mac", "worktree-setup", "other-chat"],
    ["env", "mac", "git-status", "other-chat"],
    ["env", "mac", "timeline", "chat"],
    ["env", "mac", "pr", "project"],
  ];

  for (const queryKey of included) {
    assert.equal(matches({ queryKey }), true, JSON.stringify(queryKey));
  }

  for (const queryKey of excluded) {
    assert.equal(matches({ queryKey }), false, JSON.stringify(queryKey));
  }
});

test("scratch chat creation leaves worktree caches alone", () => {
  const matches = createRefresh("mac", null, "scratch");

  assert.equal(matches({ queryKey: ["env", "mac", "conversations"] }), true);
  assert.equal(matches({ queryKey: ["env", "mac", "worktrees", "all"] }), false);
});
