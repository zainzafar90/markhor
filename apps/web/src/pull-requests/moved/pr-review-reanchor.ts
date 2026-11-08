/* ported from T3 Code (MIT): apps/web/src/reviewCommentContext.ts */
import type { PrSide } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PrFile } from "../../contract/git/pull-request-detail-contract.ts";
import type { PrLineComment } from "../../contract/git/pull-request-write-contract.ts";
import type { PatchLine } from "../../git/diff-patch.ts";
import { diffLineIndex } from "../thread/pr-thread-place.ts";

export type Anchoring = "in_diff" | "outdated" | "unchecked";

function hunkOf(lines: readonly PatchLine[], index: number): number {
  return lines.slice(0, index + 1).filter((line) => line.kind === "hunk").length;
}

function inOneHunk(
  lines: readonly PatchLine[],
  comment: { line: number; start_line: number | null; side: PrSide },
): boolean {
  const last = diffLineIndex(lines, comment.line, comment.side);

  if (last < 0) {
    return false;
  }

  if (comment.start_line === null) {
    return true;
  }

  const first = diffLineIndex(lines, comment.start_line, comment.side);

  return first >= 0 && hunkOf(lines, first) === hunkOf(lines, last);
}

/* null lines: patch unreadable, claim nothing */
export function anchoringOf(
  comment: PrLineComment,
  files: readonly PrFile[],
  lines: readonly PatchLine[] | null,
): Anchoring {
  if (!files.some((file) => file.path === comment.path)) {
    return "outdated";
  }

  if (lines === null) {
    return "unchecked";
  }

  return inOneHunk(lines, comment) ? "in_diff" : "outdated";
}
