import type {
  KeepReason,
  RemoveWorktreeReply,
  WorktreeKind,
  WorktreeList,
  WorktreeRemoval,
  WorktreeState,
  WorktreeStatus,
} from "../../contract/git/worktree-contract.ts";
import type { ApiResult } from "../../api/api-result.ts";
import { uuidV7 } from "../../api/uuid-v7.ts";
import { nowIso, type MockJournal } from "../mock-journal.ts";
import { ok, rejection } from "../mock-reply.ts";
import { liveProject, type MockProject, type MockWorktree } from "./mock-workspace-state.ts";
import { emitWorkspace } from "./mock-workspace-emit.ts";

const BASE_COMMIT = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

export function shortChatId(conversationId: string): string {
  return conversationId.replaceAll("-", "").slice(-12);
}

type WorktreeOptions = { base?: string; branch?: string };

export function addMockWorktree(
  journal: MockJournal,
  project: MockProject,
  conversationId: string,
  kind: WorktreeKind,
  options: WorktreeOptions = {},
): MockWorktree {
  const prefix = journal.workspace.worktreeSettings.worktree_branch_prefix;
  const worktree: MockWorktree = {
    worktree_id: uuidV7(),
    project_id: project.project_id,
    conversation_id: conversationId,
    kind,
    path: kind === "folder" ? `${project.path}/.markhor-worktrees/${conversationId}` : project.path,
    branch: options.branch ?? `${prefix}${shortChatId(conversationId)}`,
    base_branch: options.base ?? project.branch,
    base_commit: BASE_COMMIT,
    state: "active",
    pr_url: null,
    pr_number: null,
    created_at: nowIso(),
    uncommitted: 0,
    unpushed: 0,
    commits: 0,
    merged: false,
  };

  journal.workspace.worktrees.set(worktree.worktree_id, worktree);

  if (kind === "folder") {
    journal.workspace.setups.set(conversationId, {
      environment_id: journal.environmentId,
      conversation_id: conversationId,
      steps: [
        { stage: "copy_files", status: "succeeded", detail: "2 files copied" },
        { stage: "script", status: "succeeded", detail: "pnpm install" },
      ],
      run_id: null,
    });
  }

  return worktree;
}

export function setWorktreeState(
  journal: MockJournal,
  worktree: MockWorktree,
  state: WorktreeState,
): void {
  if (worktree.state === state) {
    return;
  }

  worktree.state = state;
  emitWorkspace(journal, worktree.conversation_id, {
    type: "worktree.state_changed",
    data: { worktree_id: worktree.worktree_id, state },
  });
}

function statusOf(worktree: MockWorktree): WorktreeStatus {
  const { commits: _commits, merged: _merged, sizeBytes, ...status } = worktree;

  return { ...status, size_bytes: sizeBytes ?? null };
}

export function keepReasons(journal: MockJournal, worktree: MockWorktree): KeepReason[] {
  const reasons: KeepReason[] = [];

  if (worktree.uncommitted !== 0) {
    reasons.push("uncommitted_changes");
  }

  if (worktree.unpushed !== 0) {
    reasons.push("unpushed_commits");
  }

  if (!worktree.merged) {
    reasons.push("not_merged");
  }

  if (journal.conversations.get(worktree.conversation_id)?.activeRun) {
    reasons.push("run_active");
  }

  return reasons;
}

/* all checks reported together; nothing changes when kept */
export function tryRemoveWorktree(journal: MockJournal, worktree: MockWorktree): WorktreeRemoval {
  if (worktree.state === "removed") {
    return { worktree_id: worktree.worktree_id, outcome: "removed" };
  }

  const reasons = keepReasons(journal, worktree);

  if (reasons.length > 0) {
    return { worktree_id: worktree.worktree_id, outcome: "kept", reasons };
  }

  setWorktreeState(journal, worktree, "removed");

  return { worktree_id: worktree.worktree_id, outcome: "removed" };
}

export function removeMockWorktree(
  journal: MockJournal,
  worktreeId: string,
): ApiResult<RemoveWorktreeReply> {
  const worktree = journal.workspace.worktrees.get(worktreeId);

  if (!worktree) {
    return rejection(journal, "not_found", "unknown worktree");
  }

  return ok(200, {
    environment_id: journal.environmentId,
    ...tryRemoveWorktree(journal, worktree),
  });
}

export function listMockWorktrees(
  journal: MockJournal,
  projectId: string | null,
): ApiResult<WorktreeList> {
  const { workspace } = journal;

  if (projectId !== null && !liveProject(workspace, projectId)) {
    return rejection(journal, "not_found", "unknown project");
  }

  const worktrees = [...workspace.worktrees.values()]
    .filter((worktree) => worktree.state !== "removed")
    .filter((worktree) => projectId === null || worktree.project_id === projectId)
    .toSorted((left, right) => right.created_at.localeCompare(left.created_at))
    .map(statusOf);

  return ok(200, {
    environment_id: journal.environmentId,
    worktrees,
    untracked:
      projectId === null
        ? []
        : workspace.untracked.filter((untracked) => untracked.project_id === projectId),
  });
}
