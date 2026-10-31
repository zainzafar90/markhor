import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readGitStatusReply } from "../../contract/git/git-status-contract.ts";
import { readWorktreeList } from "../../contract/git/worktree-contract.ts";
import { deckBranch } from "./deck-branch-model.ts";

const fixtures = new URL("../../../../../crates/contract/fixtures/", import.meta.url);
const status = readGitStatusReply(
  JSON.parse(readFileSync(new URL("reply-git-status.json", fixtures), "utf8")),
);
const worktree = readWorktreeList(
  JSON.parse(readFileSync(new URL("worktree-list.json", fixtures), "utf8")),
).worktrees[0]!;

test("Deck includes local branch, dirty state and PR in its existing suffix", () => {
  const parts = deckBranch(
    { branch: null, worktree: null, pr: null },
    { ...status, branch: "feature/local", uncommitted: 2 },
    null,
  );

  assert.equal(parts?.branch, "feature/local");
  assert.equal(parts?.dirty, true);
  assert.equal(parts?.pr, status.pr?.number ?? null);
});

test("Deck uses loaded worktree dirty and PR data before git status arrives", () => {
  const parts = deckBranch({ branch: worktree.branch, worktree: worktree.state, pr: 9 }, null, {
    ...worktree,
    uncommitted: 1,
    pr_number: 9,
  });

  assert.equal(parts?.branch, worktree.branch);
  assert.equal(parts?.dirty, true);
  assert.equal(parts?.pr, 9);
});

test("Deck hides a removed worktree's stale branch", () => {
  assert.equal(deckBranch({ branch: "old", worktree: "removed", pr: null }, null, null), null);
  assert.equal(
    deckBranch({ branch: "old", worktree: "removed", pr: null }, null, {
      ...worktree,
      state: "removed",
    }),
    null,
  );
});
