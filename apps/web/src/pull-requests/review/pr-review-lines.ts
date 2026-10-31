import type { PrSide } from "../../contract/git/pull-request-conversation-contract.ts";
import type { PatchLine } from "../../git/diff-patch.ts";

export type ReviewAnchor = { line: number; start_line: number | null; side: PrSide };

function numberOn(line: PatchLine, side: PrSide): number | null {
  return side === "left" ? line.oldNo : line.newNo;
}

/* GitHub numbers context lines on the right; a range follows its last line */
export function reviewAnchor(
  lines: readonly PatchLine[],
  a: number,
  b: number,
): ReviewAnchor | null {
  const picked = lines
    .slice(Math.min(a, b), Math.max(a, b) + 1)
    .filter((line) => line.kind === "add" || line.kind === "del" || line.kind === "context");
  const last = picked.at(-1);

  if (last === undefined) {
    return null;
  }

  const side: PrSide = last.kind === "del" ? "left" : "right";
  const line = numberOn(last, side);

  if (line === null) {
    return null;
  }

  const numbers = picked.flatMap((each) => {
    const no = numberOn(each, side);

    return no === null ? [] : [no];
  });
  const first = Math.min(...numbers);

  return { line, start_line: first < line ? first : null, side };
}
