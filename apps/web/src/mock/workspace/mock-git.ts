import type { DiffReply, PublishBody, PublishReply } from "../../contract/git/git-contract.ts";
import type { ApiResult } from "../../api/api-result.ts";
import type { MockConversation, MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { addMockWorktree, shortChatId } from "./mock-worktrees.ts";
import {
  liveProject,
  liveWorktreeOf,
  type MockProject,
  type MockWorktree,
} from "./mock-workspace-state.ts";
import { emitWorkspace } from "./mock-workspace-emit.ts";

export type GitTarget = { conversation: MockConversation; project: MockProject };

export function gitTarget(
  journal: MockJournal,
  conversationId: string,
): GitTarget | ApiResult<never> {
  const conversation = journal.conversations.get(conversationId);

  if (!conversation) {
    return rejection(journal, "not_found", "unknown conversation");
  }

  const project =
    conversation.projectId === null ? null : liveProject(journal.workspace, conversation.projectId);

  if (!project || !project.isGitRepo) {
    return rejection(journal, "not_a_git_repo", `${conversation.cwd} is not a git repository`);
  }

  return { conversation, project };
}

export function mockDiff(journal: MockJournal, conversationId: string): ApiResult<DiffReply> {
  const target = gitTarget(journal, conversationId);

  if ("kind" in target) {
    return target;
  }

  const worktree = liveWorktreeOf(journal.workspace, conversationId);

  return ok(200, {
    environment_id: journal.environmentId,
    conversation_id: conversationId,
    branch: worktree?.branch ?? target.project.branch,
    base_branch: worktree?.base_branch ?? target.project.branch,
    base_commit: worktree?.base_commit ?? "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
    has_remote: target.project.remoteUrl !== null,
    files: journal.workspace.diffs.get(conversationId) ?? [],
    truncated: false,
  });
}

function prBranch(journal: MockJournal, target: GitTarget): MockWorktree {
  const existing = liveWorktreeOf(journal.workspace, target.conversation.id);

  if (existing) {
    return existing;
  }

  const worktree = addMockWorktree(journal, target.project, target.conversation.id, "branch");

  worktree.uncommitted = journal.workspace.diffs.get(target.conversation.id)?.length ?? 0;
  emitWorkspace(journal, target.conversation.id, {
    type: "worktree.created",
    data: {
      worktree_id: worktree.worktree_id,
      project_id: worktree.project_id,
      kind: worktree.kind,
      path: worktree.path,
      branch: worktree.branch,
      base_branch: worktree.base_branch,
      base_commit: worktree.base_commit,
    },
  });

  return worktree;
}

const GH_MESSAGES = {
  gh_missing: "gh is not installed on this machine",
  gh_logged_out: "gh is not signed in on this machine; run gh auth login there",
} as const;

/* converges: each step skipped once done */
export function mockPublish(
  journal: MockJournal,
  conversationId: string,
  _body: PublishBody,
): ApiResult<PublishReply> {
  const target = gitTarget(journal, conversationId);
  const fault = journal.workspace.publishFault;

  if ("kind" in target) {
    return target;
  }

  if (target.conversation.activeRun) {
    return rejection(journal, "run_active", "a run is going in this chat; wait for it to end");
  }

  const worktree = prBranch(journal, target);

  if ((worktree.uncommitted ?? 0) === 0 && worktree.commits === 0) {
    return rejection(journal, "no_changes", "nothing to commit and nothing ahead of main");
  }

  if (fault === "git_timeout") {
    return rejection(journal, "git_timeout", "git push timed out after 120 s; outcome unknown");
  }

  if ((worktree.uncommitted ?? 0) > 0) {
    worktree.uncommitted = 0;
    worktree.commits += 1;
    worktree.unpushed = (worktree.unpushed ?? 0) + 1;
  }

  if (fault === "gh_missing" || fault === "gh_logged_out") {
    return rejection(journal, fault, GH_MESSAGES[fault]);
  }

  const folder = target.project.path.split("/").at(-1) ?? "repo";
  const createdRepo = target.project.remoteUrl === null;

  target.project.remoteUrl ??= `https://github.com/zain/${folder}`;

  if (fault === "push_rejected") {
    return rejection(journal, "push_rejected", "the remote has commits this branch lacks");
  }

  worktree.unpushed = 0;
  worktree.pr_number ??= journal.workspace.nextPr++;
  worktree.pr_url ??= `${target.project.remoteUrl}/pull/${worktree.pr_number}`;

  const commit = `${shortChatId(conversationId)}${"0".repeat(28)}`;

  emitWorkspace(journal, conversationId, {
    type: "worktree.published",
    data: {
      worktree_id: worktree.worktree_id,
      commit,
      pr_url: worktree.pr_url,
      pr_number: worktree.pr_number,
    },
  });

  return ok(200, {
    environment_id: journal.environmentId,
    conversation_id: conversationId,
    worktree_id: worktree.worktree_id,
    branch: worktree.branch,
    commit,
    pr_url: worktree.pr_url,
    pr_number: worktree.pr_number,
    published_repo_url: createdRepo ? target.project.remoteUrl : null,
  });
}
