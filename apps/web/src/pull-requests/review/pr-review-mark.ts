import type { PrLineComment } from "../../contract/git/pull-request-write-contract.ts";
import type { PatchLine } from "../../git/diff-patch.ts";
import type { ReanchorState } from "../moved/pr-review-reanchor-state.ts";

/* left sits on deleted lines, right on others */
export function isMarked(
  comments: readonly PrLineComment[],
  path: string,
  line: PatchLine | undefined,
): boolean {
  if (
    line === undefined ||
    (line.kind !== "add" && line.kind !== "del" && line.kind !== "context")
  ) {
    return false;
  }

  return comments.some((comment) => {
    const number = comment.side === "left" ? line.oldNo : line.newNo;
    const onSide = comment.side === "left" ? line.kind === "del" : line.kind !== "del";

    return (
      comment.path === path &&
      onSide &&
      number !== null &&
      number >= (comment.start_line ?? comment.line) &&
      number <= comment.line
    );
  });
}

/* only a finished check claims outdated */
export function isOutdated(state: ReanchorState, index: number): boolean {
  return state.kind === "done" && state.anchoring[index] === "outdated";
}
