import assert from "node:assert/strict";
import { test } from "node:test";

import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";
import { sortWorktrees } from "./worktree-sort.ts";

function entry(branch: string, created: string, size: number | null): WorktreeStatus {
  return {
    worktree_id: branch,
    project_id: "p",
    kind: "folder",
    path: `/p/${branch}`,
    branch,
    base_branch: "main",
    base_commit: "c",
    conversation_id: branch,
    state: "active",
    pr_url: null,
    pr_number: null,
    created_at: created,
    uncommitted: 0,
    unpushed: 0,
    size_bytes: size,
  };
}

const list = [
  entry("a", "2026-10-01T00:00:00Z", 10),
  entry("b", "2026-10-03T00:00:00Z", null),
  entry("c", "2026-10-02T00:00:00Z", 500),
];

test("newest first by creation time", () => {
  assert.deepEqual(
    sortWorktrees(list, "newest").map((each) => each.branch),
    ["b", "c", "a"],
  );
});

test("largest first, unmeasured last", () => {
  assert.deepEqual(
    sortWorktrees(list, "largest").map((each) => each.branch),
    ["c", "a", "b"],
  );
});
