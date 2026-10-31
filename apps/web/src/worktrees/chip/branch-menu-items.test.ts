import assert from "node:assert/strict";
import { test } from "node:test";

import type { WorktreeStatus } from "../../contract/git/worktree-contract.ts";
import { branchMenuItems, type BranchMenuInputs } from "./branch-menu-items.ts";

const worktree: WorktreeStatus = {
  worktree_id: "w",
  project_id: "p",
  kind: "folder",
  path: "/p/.markhor-worktrees/c",
  branch: "markhor/c",
  base_branch: "main",
  base_commit: "abc",
  conversation_id: "c",
  state: "active",
  pr_url: null,
  pr_number: null,
  created_at: "2026-10-01T00:00:00Z",
  uncommitted: 0,
  unpushed: 0,
  size_bytes: null,
};

function inputs(patch: Partial<BranchMenuInputs>): BranchMenuInputs {
  return {
    branch: "markhor/c",
    worktree,
    inProject: true,
    folderOpenable: true,
    onCopy() {},
    onOpenFolder() {},
    onDialog() {},
    ...patch,
  };
}

function ids(patch: Partial<BranchMenuInputs>): string[] {
  return branchMenuItems(inputs(patch)).map((item) => item.id);
}

test("a worktree chat can rename, move home or remove", () => {
  assert.deepEqual(ids({}), ["copy", "open-folder", "rename", "move-local", "remove"]);
});

test("a local project chat can move to a new worktree", () => {
  assert.deepEqual(ids({ worktree: null }), ["copy", "open-folder", "move-worktree"]);
  assert.deepEqual(ids({ worktree: null, inProject: false }), ["copy", "open-folder"]);
});

test("a branch with a PR can't be renamed", () => {
  const items = branchMenuItems(inputs({ worktree: { ...worktree, pr_number: 12 } }));

  assert.equal(items.find((item) => item.id === "rename")?.disabled, true);
});

test("opening a folder is hidden outside the desktop app", () => {
  const items = branchMenuItems(inputs({ folderOpenable: false }));

  assert.equal(
    items.some((item) => item.id === "open-folder"),
    false,
  );
});
