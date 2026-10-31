import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import type { GitStatusReply } from "../../contract/git/git-status-contract.ts";
import type { WorktreeStatus } from "../../contract/git/worktree-contract.ts";
import { branchChipParts, type BranchChipParts } from "../../worktrees/chip/branch-chip-model.ts";

export function deckBranch(
  row: Pick<ChatRow, "branch" | "worktree" | "pr">,
  status: GitStatusReply | null,
  worktree: WorktreeStatus | null,
): BranchChipParts | null {
  const parts = branchChipParts(status, worktree?.state === "removed" ? null : worktree);

  if (parts !== null) {
    return parts;
  }

  if (row.branch === null || row.worktree === "removed") {
    return null;
  }

  return { branch: row.branch, ahead: 0, behind: 0, dirty: false, pr: row.pr };
}
