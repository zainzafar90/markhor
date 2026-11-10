import type { ApiResult } from "../../api/api-result.ts";
import type {
  ChecksSummary,
  GitBranchList,
  GitStatusReply,
  PrState,
} from "../../contract/git/git-status-contract.ts";
import type { MockJournal } from "../mock-journal.ts";
import { sceneOf } from "../mock-pr-scenes.ts";
import { ok } from "../mock-reply.ts";
import { gitTarget, type GitTarget } from "./mock-git.ts";
import { liveWorktreeOf } from "./mock-workspace-state.ts";

/* what the mock remembers beyond the worktree row */
export type MockGitExtra = {
  uncommitted: number | null;
  unpushed: number;
  pushed: boolean;
  behind: number;
  current: string | null;
  branches: string[];
  prState: PrState;
  checks: ChecksSummary;
  prNumber: number | null;
  head: string;
};

const extras = new WeakMap<MockJournal, Map<string, MockGitExtra>>();

export function gitExtra(journal: MockJournal, conversationId: string): MockGitExtra {
  const all = extras.get(journal) ?? new Map<string, MockGitExtra>();
  const found = all.get(conversationId);

  extras.set(journal, all);

  if (found) {
    return found;
  }

  const created: MockGitExtra = {
    uncommitted: null,
    unpushed: 0,
    pushed: false,
    behind: 0,
    current: null,
    branches: [],
    prState: "open",
    checks: "passing",
    prNumber: null,
    head: sceneOf(liveWorktreeOf(journal.workspace, conversationId)?.pr_number ?? 0, 0).header
      .head_sha,
  };

  all.set(conversationId, created);

  return created;
}

export function dirtyCount(journal: MockJournal, target: GitTarget, extra: MockGitExtra): number {
  const worktree = liveWorktreeOf(journal.workspace, target.conversation.id);

  return (
    extra.uncommitted ??
    worktree?.uncommitted ??
    journal.workspace.diffs.get(target.conversation.id)?.length ??
    0
  );
}

export function setDirty(
  journal: MockJournal,
  target: GitTarget,
  extra: MockGitExtra,
  n: number,
): void {
  const worktree = liveWorktreeOf(journal.workspace, target.conversation.id);

  extra.uncommitted = n;

  if (worktree) {
    worktree.uncommitted = n;
  }
}

export function branchOf(journal: MockJournal, target: GitTarget, extra: MockGitExtra): string {
  const worktree = liveWorktreeOf(journal.workspace, target.conversation.id);

  return worktree?.branch ?? extra.current ?? target.project.branch;
}

export function mockGitStatus(
  journal: MockJournal,
  conversationId: string,
  refresh: boolean,
): ApiResult<GitStatusReply> {
  const target = gitTarget(journal, conversationId);

  if ("kind" in target) {
    return target;
  }

  const extra = gitExtra(journal, conversationId);
  const worktree = liveWorktreeOf(journal.workspace, conversationId);
  const branch = branchOf(journal, target, extra);
  const remote = target.project.remoteUrl === null ? null : "origin";
  const unpushed = worktree?.unpushed ?? extra.unpushed;
  const number = worktree?.pr_number ?? extra.prNumber;
  const files = journal.workspace.diffs.get(conversationId) ?? [];
  const dirty = dirtyCount(journal, target, extra);
  const pushed = extra.pushed || number !== null;

  return ok(200, {
    environment_id: journal.environmentId,
    conversation_id: conversationId,
    folder: worktree?.path ?? target.project.path,
    branch,
    base_branch: worktree?.base_branch ?? target.project.branch,
    default_branch: target.project.branch,
    detached: false,
    no_commits: false,
    remote,
    upstream: pushed ? `origin/${branch}` : null,
    ahead: pushed ? (unpushed ?? 0) : null,
    behind: pushed ? extra.behind : null,
    uncommitted: dirty,
    unpushed,
    files: files
      .slice(0, dirty)
      .map((file) => ({ path: file.path, old_path: file.old_path, status: file.status })),
    files_truncated: false,
    pr:
      number === null
        ? null
        : {
            number,
            url: `${target.project.remoteUrl ?? "https://github.com/zain/repo"}/pull/${number}`,
            state: refresh ? extra.prState : null,
            checks: refresh ? extra.checks : null,
            head: refresh ? extra.head : null,
          },
    pr_unavailable: null,
    fetch: refresh ? "done" : "not_run",
  });
}

export function mockGitBranches(
  journal: MockJournal,
  conversationId: string,
  q: string,
): ApiResult<GitBranchList> {
  const target = gitTarget(journal, conversationId);

  if ("kind" in target) {
    return target;
  }

  const extra = gitExtra(journal, conversationId);
  const all = [...new Set([target.project.branch, ...extra.branches])];

  return ok(200, {
    environment_id: journal.environmentId,
    conversation_id: conversationId,
    current: branchOf(journal, target, extra),
    branches: all.filter((name) => name.includes(q.trim().toLowerCase())),
    truncated: false,
  });
}
