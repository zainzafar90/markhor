export type ReplyRef = { blockId: string; ordinal: number; text: string };

/* letters and digits only: Markdown marks drop out of both sides */
const MARKS = /[^\p{L}\p{N}]+/gu;
const START_CHARS = 60;

function squash(text: string): string {
  return text.replace(MARKS, "").toLowerCase();
}

/* replies oldest first; the newest holding the quote's start wins */
export function findQuotedReply(
  replies: readonly ReplyRef[],
  quote: string,
): { blockId: string; ordinal: number } | null {
  const start = squash(quote).slice(0, START_CHARS);

  if (start === "") {
    return null;
  }

  for (let index = replies.length - 1; index >= 0; index -= 1) {
    const hit = replies[index];

    if (hit && squash(hit.text).includes(start)) {
      return { blockId: hit.blockId, ordinal: hit.ordinal };
    }
  }

  return null;
}
