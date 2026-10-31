import type { GitStatusReply } from "../../contract/git/git-status-contract.ts";
import type { WorktreeStatus } from "../../contract/git/worktree-contract.ts";

export type BranchChipParts = {
  branch: string;
  ahead: number;
  behind: number;
  dirty: boolean;
  pr: number | null;
};

/* git status wins; worktree row fills in earlier */
export function branchChipParts(
  status: GitStatusReply | null,
  worktree: WorktreeStatus | null,
): BranchChipParts | null {
  const branch = status?.branch ?? worktree?.branch ?? null;

  if (branch === null) {
    return null;
  }

  return {
    branch,
    ahead: status?.ahead ?? 0,
    behind: status?.behind ?? 0,
    dirty: (status?.uncommitted ?? worktree?.uncommitted ?? 0) > 0,
    pr: status?.pr?.number ?? worktree?.pr_number ?? null,
  };
}

export function branchChipLabel(parts: BranchChipParts): string {
  const notes = [
    parts.ahead > 0 ? `${parts.ahead} ahead` : null,
    parts.behind > 0 ? `${parts.behind} behind` : null,
    parts.dirty ? "uncommitted changes" : null,
    parts.pr === null ? null : `PR ${parts.pr}`,
  ].filter((note) => note !== null);

  return notes.length === 0
    ? `Branch ${parts.branch}`
    : `Branch ${parts.branch}, ${notes.join(", ")}`;
}
