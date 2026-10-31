import type { WorktreeStatus } from "../contract/git/worktree-contract.ts";

const UNITS = ["B", "KB", "MB", "GB", "TB"] as const;

export function formatBytes(bytes: number): string {
  let value = bytes;
  let unit = 0;

  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }

  const digits = unit === 0 || value >= 10 ? 0 : 1;

  return `${value.toFixed(digits)} ${UNITS[unit]}`;
}

/* "~" marks a size the five-second cap cut short */
export function sizeLabel(worktree: Pick<WorktreeStatus, "size_bytes" | "size_approx">): string {
  if (worktree.size_bytes === null) {
    return "size unknown";
  }

  return `${worktree.size_approx === true ? "~" : ""}${formatBytes(worktree.size_bytes)}`;
}

export function totalSizeLabel(
  worktrees: readonly Pick<WorktreeStatus, "size_bytes">[],
): string | null {
  const known = worktrees.flatMap((each) => (each.size_bytes === null ? [] : [each.size_bytes]));

  if (known.length === 0) {
    return null;
  }

  const partial = known.length < worktrees.length ? "+" : "";

  return `${formatBytes(known.reduce((sum, each) => sum + each, 0))}${partial}`;
}
