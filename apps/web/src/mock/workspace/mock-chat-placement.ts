import type { CreateConversation } from "../../contract/conversation/conversation-contract.ts";
import type { Harness } from "../../contract/agent/harness-contract.ts";
import type { ApiResult } from "../../api/api-result.ts";
import type { MockConversation, MockJournal } from "../mock-journal.ts";
import { rejection } from "../mock-reply.ts";
import { addMockWorktree } from "./mock-worktrees.ts";
import { liveProject, type MockProject } from "./mock-workspace-state.ts";
import { emitWorkspace } from "./mock-workspace-emit.ts";

export type Placement = { harness: Harness; project: MockProject | null };

/* checks run before anything is stored */
export function placeMockChat(
  journal: MockJournal,
  body: CreateConversation,
): Placement | ApiResult<never> {
  if (body.project_id === null) {
    return body.mode === "worktree"
      ? rejection(journal, "invalid", "worktree mode needs a project")
      : { harness: body.harness ?? journal.harnesses[0] ?? "claude", project: null };
  }

  const project = liveProject(journal.workspace, body.project_id);

  if (!project) {
    return rejection(journal, "not_found", "unknown project");
  }

  if (body.cwd !== null) {
    return rejection(journal, "invalid", "cwd must be null in a project");
  }

  if (body.mode === "worktree" && !project.isGitRepo) {
    return rejection(journal, "not_a_git_repo", `${project.path} is not a git repository`);
  }

  return { harness: body.harness ?? project.default_harness, project };
}

/* worktree add first, then the records */
export function attachMockWorktree(
  journal: MockJournal,
  conversation: MockConversation,
  project: MockProject,
  base?: string,
  branch?: string,
): void {
  const worktree = addMockWorktree(journal, project, conversation.id, "folder", { base, branch });

  conversation.worktreeId = worktree.worktree_id;
  conversation.cwd = worktree.path;
  emitWorkspace(journal, conversation.id, {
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
}

export function touchMockProject(journal: MockJournal, projectId: string | null): void {
  const project = projectId === null ? null : liveProject(journal.workspace, projectId);

  if (project) {
    project.last_active_at = new Date().toISOString();
  }
}
