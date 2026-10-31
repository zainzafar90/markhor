import type { WorktreeStatus } from "../../contract/git/worktree-contract.ts";
import type { ForceRemove } from "../../contract/git/worktree-edit-contract.ts";

/* exact, case-sensitive: the branch is what is at stake */
export function confirmationMatches(typed: string, branch: string): boolean {
  return typed === branch;
}

/* null: counts unknown, so what would be lost is unknown */
export function forceRemoveBody(
  worktree: Pick<WorktreeStatus, "branch" | "uncommitted" | "unpushed">,
  typed: string,
): ForceRemove | null {
  const { uncommitted, unpushed } = worktree;

  if (uncommitted === null || unpushed === null) {
    return null;
  }

  if (!confirmationMatches(typed, worktree.branch)) {
    return null;
  }

  return { uncommitted, unpushed, confirmation: typed };
}
