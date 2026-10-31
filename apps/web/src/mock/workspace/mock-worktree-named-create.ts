import type { CreateConversation } from "../../contract/conversation/conversation-contract.ts";
import { branchProblem } from "../../worktrees/new-chat/branch-name.ts";
import type { MockJournal } from "../mock-journal.ts";

export function namedBranchProblem(journal: MockJournal, body: CreateConversation): string | null {
  if (body.branch === undefined) {
    return null;
  }

  if (body.project_id === null || body.mode !== "worktree" || body.reuse_worktree !== undefined) {
    return "branch needs a new worktree";
  }

  const invalid = branchProblem(body.branch);

  if (invalid !== null) {
    return invalid;
  }

  const project = journal.workspace.projects.get(body.project_id);
  const taken = [...journal.workspace.worktrees.values()].some(
    (worktree) => worktree.project_id === body.project_id && worktree.branch === body.branch,
  );

  return taken || project?.branch === body.branch
    ? "Branch already exists; choose another name"
    : null;
}
