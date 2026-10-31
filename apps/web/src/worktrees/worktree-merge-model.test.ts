import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { readGitStatusReply } from "../contract/git/git-status-contract.ts";
import { readWorktreeList } from "../contract/git/worktree-contract.ts";
import { worktreeMergeReason } from "./worktree-merge-model.ts";

const fixtures = new URL("../../../../crates/contract/fixtures/", import.meta.url);
const status = readGitStatusReply(
  JSON.parse(readFileSync(new URL("reply-git-status.json", fixtures), "utf8")),
);
const worktree = readWorktreeList(
  JSON.parse(readFileSync(new URL("worktree-list.json", fixtures), "utf8")),
).worktrees[0]!;
const ready = {
  ...status,
  branch: worktree.branch,
  uncommitted: 0,
  unpushed: 0,
  pr: {
    number: 7,
    url: "https://example.test/pr/7",
    head: "abc",
    state: "open",
    checks: "passing",
  } as const,
};

test("worktree merge explains that an open PR is required", () => {
  assert.match(worktreeMergeReason({ ...worktree, pr_number: null }) ?? "", /PR/);
});

test("worktree merge prechecks clean pushed state and the current branch", () => {
  const row = { ...worktree, pr_number: 7, state: "active" as const, kind: "folder" as const };

  assert.equal(worktreeMergeReason(row, ready), null);
  assert.match(worktreeMergeReason(row, { ...ready, uncommitted: 1 }) ?? "", /uncommitted/);
  assert.match(worktreeMergeReason(row, { ...ready, unpushed: 1 }) ?? "", /Push/);
  assert.match(worktreeMergeReason(row, { ...ready, branch: "other" }) ?? "", /branch/);
});

test("worktree merge blocks missing, changed, draft and closed PR data", () => {
  const row = { ...worktree, pr_number: 7, state: "active" as const, kind: "folder" as const };

  assert.match(worktreeMergeReason(row, null) ?? "", /Reading/);
  assert.match(worktreeMergeReason(row, { ...ready, pr: null }) ?? "", /PR/);
  assert.match(
    worktreeMergeReason(row, { ...ready, pr: { ...ready.pr, number: 8 } }) ?? "",
    /changed/,
  );
  assert.match(
    worktreeMergeReason(row, { ...ready, pr: { ...ready.pr, head: null } }) ?? "",
    /Reading/,
  );
  assert.match(
    worktreeMergeReason(row, { ...ready, pr: { ...ready.pr, state: "draft" } }) ?? "",
    /draft/,
  );
  assert.match(
    worktreeMergeReason(row, { ...ready, pr: { ...ready.pr, state: "closed" } }) ?? "",
    /open/,
  );
});
