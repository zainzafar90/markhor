import type { PatchLine } from "../../git/diff-patch.ts";
import { capQuote, type ReplyComment } from "../../reply-comments/reply-comment-format.ts";
import { rangeComment } from "../../reply-comments/reply-comment-range.ts";

/* the tray item for "Add to agent"; it never goes to GitHub */
export function agentComment(input: {
  id: string;
  lines: readonly PatchLine[];
  a: number;
  b: number;
  path: string;
  text: string;
}): ReplyComment | null {
  const range = rangeComment(input.lines, input.a, input.b);

  if (range === null) {
    return null;
  }

  return {
    id: input.id,
    quote: capQuote(range.quote),
    comment: input.text.trim(),
    source: { path: input.path, from: range.from, to: range.to },
  };
}
