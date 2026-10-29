import type { KeepReason, WorktreeState, WorktreeStatus } from "../contract/worktree-contract.ts";

export const WORKTREE_STATE_LABEL: Record<WorktreeState, string> = {
  active: "Active",
  merged: "Merged",
  abandoned: "Kept after archive",
  removed: "Removed",
};

const KEEP_REASON: Record<KeepReason, string> = {
  uncommitted_changes: "it has uncommitted changes",
  unpushed_commits: "it has commits that aren't pushed",
  not_merged: "its branch isn't merged yet",
  run_active: "a run is going in its chat",
  terminal_open: "a terminal is open in it",
  shared: "another open chat uses it",
};

/* "kept because it has … and …" */
export function keptBecause(reasons: readonly KeepReason[]): string {
  const parts = reasons.map((reason) => KEEP_REASON[reason]);

  if (parts.length === 0) {
    return "Kept.";
  }

  const last = parts.pop();

  return parts.length === 0
    ? `Kept because ${last}.`
    : `Kept because ${parts.join(", ")} and ${last}.`;
}

function plural(count: number, word: string): string {
  return `${count} ${word}${count === 1 ? "" : "s"}`;
}

/* null counts mean git couldn't tell */
export function worktreeCounts(worktree: Pick<WorktreeStatus, "uncommitted" | "unpushed">): string {
  const uncommitted =
    worktree.uncommitted === null ? "uncommitted unknown" : `${worktree.uncommitted} uncommitted`;
  const unpushed =
    worktree.unpushed === null ? "unpushed unknown" : plural(worktree.unpushed, "unpushed commit");

  return `${uncommitted} · ${unpushed}`;
}
