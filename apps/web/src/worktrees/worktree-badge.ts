import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";

export type WorktreeBadge = { kind: "merged" | "stale" | "idle"; label: string };

const DAY_MS = 86_400_000;

export const DEFAULT_IDLE_DAYS = 14;

/* stale: idle and nothing to lose; idle: idle with work */
export function worktreeBadge(
  worktree: Pick<WorktreeStatus, "state" | "uncommitted" | "unpushed" | "created_at">,
  lastActivity: string | null,
  now: number,
  idleDays: number | null,
): WorktreeBadge | null {
  if (worktree.state === "merged") {
    return { kind: "merged", label: "Merged" };
  }

  const days = idleDays ?? DEFAULT_IDLE_DAYS;
  const since = Date.parse(lastActivity ?? worktree.created_at);

  if (Number.isNaN(since) || now - since < days * DAY_MS) {
    return null;
  }

  const clean = worktree.uncommitted === 0 && worktree.unpushed === 0;

  return clean ? { kind: "stale", label: "Stale" } : { kind: "idle", label: "Idle" };
}
