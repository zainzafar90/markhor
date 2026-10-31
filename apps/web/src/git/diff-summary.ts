import type { DiffFile, DiffPatch, DiffReply } from "../contract/git/git-contract.ts";

/* mirrors markhor_contract::git caps */
export const DIFF_FILE_PATCH_CAP_BYTES = 256 * 1024;
export const DIFF_TOTAL_PATCH_CAP_BYTES = 2 * 1024 * 1024;
export const DIFF_FILE_CAP = 500;

/* files open at first until this many lines */
export const OPEN_LINE_BUDGET = 1_500;

export type DiffTotals = { files: number; additions: number; deletions: number };

export function diffTotals(files: readonly DiffFile[]): DiffTotals {
  return files.reduce(
    (totals, file) => ({
      files: totals.files + 1,
      additions: totals.additions + (file.additions ?? 0),
      deletions: totals.deletions + (file.deletions ?? 0),
    }),
    { files: 0, additions: 0, deletions: 0 },
  );
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} B`;
  }

  if (bytes < 1024 * 1024) {
    return `${Math.round(bytes / 1024)} KB`;
  }

  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

/* why a file shows no patch, or null */
export function patchNote(patch: DiffPatch): string | null {
  switch (patch.kind) {
    case "text": {
      return null;
    }
    case "binary": {
      return "Binary file, not shown";
    }
    case "too_large": {
      return `Too large to show (${formatBytes(patch.bytes)})`;
    }
  }
}

export function diffNotices(diff: Pick<DiffReply, "files" | "truncated">): string[] {
  const notices: string[] = [];
  const large = diff.files.filter((file) => file.patch.kind === "too_large").length;

  if (diff.truncated) {
    notices.push(
      `Showing the first ${DIFF_FILE_CAP} changed files; the rest are left out. Open the folder to see everything.`,
    );
  }

  if (large > 0) {
    notices.push(
      `${large} ${large === 1 ? "file is" : "files are"} too large to show here (over ${formatBytes(DIFF_FILE_PATCH_CAP_BYTES)} each, or past ${formatBytes(DIFF_TOTAL_PATCH_CAP_BYTES)} in all).`,
    );
  }

  return notices;
}

/* the same budget, spent on the list's line counts so no patch is needed to choose */
export function openAtFirstCounts(
  files: readonly { path: string; additions: number | null; deletions: number | null }[],
): Set<string> {
  const open = new Set<string>();
  let used = 0;

  for (const file of files) {
    used += (file.additions ?? 0) + (file.deletions ?? 0) + 1;

    if (used > OPEN_LINE_BUDGET && open.size > 0) {
      break;
    }

    open.add(file.path);
  }

  return open;
}

function lineCount(file: DiffFile): number {
  return file.patch.kind === "text" ? file.patch.text.split("\n").length : 1;
}

/* keeps the first paint small on huge diffs */
export function openAtFirst(files: readonly DiffFile[]): Set<string> {
  const open = new Set<string>();
  let used = 0;

  for (const file of files) {
    used += lineCount(file);

    if (used > OPEN_LINE_BUDGET && open.size > 0) {
      break;
    }

    open.add(file.path);
  }

  return open;
}
