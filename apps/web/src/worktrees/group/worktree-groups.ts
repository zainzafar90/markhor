import type { WorktreeStatus } from "../../contract/git/worktree-contract.ts";

export type WorktreeGroup = {
  projectId: string;
  title: string;
  worktrees: WorktreeStatus[];
};

export function groupWorktrees(
  sorted: readonly WorktreeStatus[],
  titleOf: (projectId: string) => string,
): WorktreeGroup[] {
  return [...Map.groupBy(sorted, (worktree) => worktree.project_id)].map(([projectId, list]) => ({
    projectId,
    title: titleOf(projectId),
    worktrees: list,
  }));
}
