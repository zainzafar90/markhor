import assert from "node:assert/strict";
import { test } from "node:test";

import type { WorktreeStatus } from "../../contract/git/worktree-contract.ts";
import { groupWorktrees } from "./worktree-groups.ts";

function entry(id: string, project: string): WorktreeStatus {
  return {
    worktree_id: id,
    project_id: project,
    kind: "folder",
    path: `/${project}/${id}`,
    branch: id,
    base_branch: "main",
    base_commit: "c",
    conversation_id: id,
    state: "active",
    pr_url: null,
    pr_number: null,
    created_at: "2026-01-01T00:00:00Z",
    uncommitted: 0,
    unpushed: 0,
    size_bytes: 1,
  };
}

test("groups by project, keeping sorted order inside and between groups", () => {
  const groups = groupWorktrees(
    [entry("a", "p1"), entry("b", "p2"), entry("c", "p1")],
    (id) => `name-${id}`,
  );

  assert.deepEqual(
    groups.map((group) => [group.title, group.worktrees.map((w) => w.worktree_id)]),
    [
      ["name-p1", ["a", "c"]],
      ["name-p2", ["b"]],
    ],
  );
});

test("no worktrees gives no groups", () => {
  assert.deepEqual(
    groupWorktrees([], () => "x"),
    [],
  );
});
