import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";

export type WorktreeBadge = { kind: "merged" | "stale" | "idle"; label: string };

const DAY_MS = 86_400_000;

const DEFAULT_IDLE_DAYS = 14;

/* idle when chat and files are both quiet */
export function worktreeBadge(
  worktree: Pick<
    WorktreeStatus,
    "state" | "uncommitted" | "unpushed" | "created_at" | "last_file_change"
  >,
  lastActivity: string | null,
  now: number,
  idleDays: number | null,
): WorktreeBadge | null {
  if (worktree.state === "merged") {
    return { kind: "merged", label: "Merged" };
  }

  const days = idleDays ?? DEFAULT_IDLE_DAYS;
  const since = Math.max(
    Date.parse(lastActivity ?? worktree.created_at),
    Date.parse(worktree.last_file_change ?? "") || 0,
  );

  if (Number.isNaN(since) || now - since < days * DAY_MS) {
    return null;
  }

  const clean = worktree.uncommitted === 0 && worktree.unpushed === 0;

  return clean ? { kind: "stale", label: "Stale" } : { kind: "idle", label: "Idle" };
}
