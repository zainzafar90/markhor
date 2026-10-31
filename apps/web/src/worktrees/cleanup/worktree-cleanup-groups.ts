import type {
  CleanupKept,
  CleanupReason,
  CleanupRemoved,
  CleanupReport,
  CleanupSkipped,
} from "../../contract/git/worktree-cleanup-contract.ts";

export const CLEANUP_REASON_LABEL: Record<CleanupReason, string> = {
  merged: "Merged",
  idle: "Idle",
};

export type CleanupGroup = { reason: CleanupReason; rows: CleanupRemoved[] };

export type CleanupPlan = {
  groups: CleanupGroup[];
  kept: CleanupKept[];
  count: number;
  ids: string[];
  skipped: CleanupSkipped[];
  /* null when any size is unmeasured */
  bytes: number | null;
};

const ORDER: readonly CleanupReason[] = ["merged", "idle"];

function totalBytes(rows: readonly CleanupRemoved[]): number | null {
  let total = 0;

  for (const row of rows) {
    if (row.size_bytes === null) {
      return null;
    }

    total += row.size_bytes;
  }

  return total;
}

/* one group per reason, empty ones dropped */
export function planCleanup(report: CleanupReport): CleanupPlan {
  const groups = ORDER.map((reason) => ({
    reason,
    rows: report.removed.filter((row) => row.reason === reason),
  })).filter((group) => group.rows.length > 0);

  return {
    groups,
    kept: report.kept,
    count: report.removed.length,
    ids: report.removed.map((row) => row.worktree_id),
    skipped: report.skipped ?? [],
    bytes: totalBytes(report.removed),
  };
}
