import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";

export const WORKTREE_SORTS = ["newest", "largest"] as const;

export type WorktreeSort = (typeof WORKTREE_SORTS)[number];

/* unmeasured sizes sort last, never as zero */
export function sortWorktrees(
  worktrees: readonly WorktreeStatus[],
  sort: WorktreeSort,
): WorktreeStatus[] {
  if (sort === "newest") {
    return worktrees.toSorted((left, right) => right.created_at.localeCompare(left.created_at));
  }

  return worktrees.toSorted((left, right) => {
    if (left.size_bytes === null || right.size_bytes === null) {
      return Number(left.size_bytes === null) - Number(right.size_bytes === null);
    }

    return right.size_bytes - left.size_bytes;
  });
}
