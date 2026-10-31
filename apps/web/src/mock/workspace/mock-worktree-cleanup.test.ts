import assert from "node:assert/strict";
import { test } from "node:test";

import type { CleanupReport } from "../../contract/git/worktree-cleanup-contract.ts";
import { createJournal, type MockJournal } from "../mock-journal.ts";
import { cleanupMock } from "./mock-worktree-edit.ts";
import type { MockWorktree } from "./mock-workspace-state.ts";

function add(journal: MockJournal, id: string): MockWorktree {
  const worktree: MockWorktree = {
    worktree_id: id,
    project_id: "project",
    conversation_id: `chat-${id}`,
    kind: "folder",
    path: `/project/.markhor-worktrees/${id}`,
    branch: `fix/${id}`,
    base_branch: "main",
    base_commit: "base",
    state: "merged",
    pr_url: null,
    pr_number: null,
    created_at: "2026-01-01T00:00:00Z",
    uncommitted: 0,
    unpushed: 0,
    commits: 1,
    merged: true,
  };

  journal.workspace.worktrees.set(id, worktree);

  return worktree;
}

function value(result: ReturnType<typeof cleanupMock>): CleanupReport {
  assert.equal(result.kind, "ok");

  if (result.kind !== "ok") {
    throw new Error("cleanup failed");
  }

  return result.value;
}

test("mock cleanup leaves IDs eligible after preview untouched", () => {
  const journal = createJournal(["fake"]);
  const first = add(journal, "first");
  const preview = value(cleanupMock(journal, { dry_run: true }));
  const later = add(journal, "later");
  const done = value(
    cleanupMock(journal, {
      dry_run: false,
      ids: preview.removed.map((row) => row.worktree_id),
    }),
  );

  assert.deepEqual(
    done.removed.map((row) => row.worktree_id),
    [first.worktree_id],
  );
  assert.equal(first.state, "removed");
  assert.equal(later.state, "merged");
});

test("mock cleanup distinguishes omitted IDs from an empty confirmed selection", () => {
  const journal = createJournal(["fake"]);
  const worktree = add(journal, "first");

  assert.deepEqual(value(cleanupMock(journal, { dry_run: false, ids: [] })).removed, []);
  assert.equal(worktree.state, "merged");
  assert.equal(value(cleanupMock(journal, { dry_run: false })).removed.length, 1);
  assert.equal(worktree.state, "removed");
});

test("mock cleanup explains missing and newly ineligible confirmed IDs", () => {
  const journal = createJournal(["fake"]);
  const worktree = add(journal, "first");

  worktree.state = "abandoned";
  worktree.merged = false;

  const done = value(cleanupMock(journal, { dry_run: false, ids: ["missing", "first"] }));

  assert.deepEqual(done.removed, []);
  assert.deepEqual(
    done.skipped?.map((row) => row.worktree_id),
    ["missing", "first"],
  );
  assert.ok(done.skipped?.every((row) => row.reason.length > 0));
  assert.equal(worktree.state, "abandoned");
});
