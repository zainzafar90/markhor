import type { BaseList } from "../contract/git/worktree-base-contract.ts";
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

/* mirrors the server's local-base rule */
export function baseHasLocalBranch(base: string, list: BaseList): boolean {
  const has = (kind: "local" | "remote", name: string) =>
    list.bases.some((row) => row.kind === kind && row.name === name);

  if (has("local", base)) {
    return true;
  }

  const short = base.slice(base.indexOf("/") + 1);

  return base.includes("/") && has("remote", base) && has("local", short);
}

function baseReason(worktree: WorktreeStatus, bases: BaseList | null): string | null {
  if (bases === null) {
    return "Reading the branch list…";
  }

  return baseHasLocalBranch(worktree.base_branch, bases)
    ? null
    : `${worktree.base_branch} has no local branch to merge into. Merge it another way.`;
}

/* with no PR the branch merges locally */
export function worktreeLocalMergeReason(
  worktree: WorktreeStatus,
  status?: GitStatusReply | null,
  bases?: BaseList | null,
): string | null {
  if (worktree.kind !== "folder" || worktree.state !== "active") {
    return "This worktree has no branch left to merge.";
  }

  const missingBase = bases === undefined ? null : baseReason(worktree, bases);

  if (missingBase) {
    return missingBase;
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
