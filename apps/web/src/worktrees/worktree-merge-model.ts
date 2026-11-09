import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";

export function worktreeMergeReason(
  worktree: WorktreeStatus,
  status?: GitStatusReply | null,
): string | null {
  if (worktree.pr_number === null) {
    return "An open PR is required here; local merges aren't available.";
  }

  if (worktree.kind !== "folder" || worktree.state === "removed" || worktree.state === "merged") {
    return "This worktree has no branch left to merge.";
  }

  if (status === undefined) {
    return null;
  }

  if (status === null || status.pr?.head == null) {
    return "Reading the current PR and branch…";
  }

  if (status.branch !== worktree.branch || status.detached) {
    return "The checked-out branch changed; refresh the worktree list.";
  }

  if (status.pr.number !== worktree.pr_number) {
    return "The PR changed; refresh the worktree list.";
  }

  if (status.uncommitted > 0) {
    return "Commit or discard uncommitted changes first.";
  }

  if (status.unpushed === null || status.unpushed > 0) {
    return "Push the branch before merging.";
  }

  if (status.pr.state === "draft") {
    return "The PR is a draft; mark it ready first.";
  }

  return status.pr.state === "open" ? null : "The PR must be open.";
}

/* with no PR the branch merges locally */
export function worktreeLocalMergeReason(
  worktree: WorktreeStatus,
  status?: GitStatusReply | null,
): string | null {
  if (worktree.kind !== "folder" || worktree.state !== "active") {
    return "This worktree has no branch left to merge.";
  }

  if (status === undefined) {
    return null;
  }

  if (status === null) {
    return "Reading the current branch…";
  }

  if (status.branch !== worktree.branch || status.detached) {
    return "The checked-out branch changed; refresh the worktree list.";
  }

  return status.uncommitted > 0 ? "Commit or discard uncommitted changes first." : null;
}

export function worktreeMergesLocally(worktree: WorktreeStatus): boolean {
  return worktree.pr_number === null;
}
