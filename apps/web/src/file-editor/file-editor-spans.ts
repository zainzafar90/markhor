import type { CodeLine } from "../markdown/parse/markdown-tree.ts";

/* equal colours for a line need no redraw */
export function sameSpans(left: CodeLine | null, right: CodeLine | null): boolean {
  if (left === right) {
    return true;
  }

  if (left === null || right === null || left.length !== right.length) {
    return false;
  }

  return left.every((span, at) => span.text === right[at]?.text && span.tone === right[at]?.tone);
}
