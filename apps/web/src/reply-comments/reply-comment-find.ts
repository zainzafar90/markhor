export type ReplyRef = { blockId: string; ordinal: number; text: string };

/* letters and digits only; Markdown marks drop out */
const MARKS = /[^\p{L}\p{N}]+/gu;
const START_CHARS = 60;

function squash(text: string): string {
  return text.replace(MARKS, "").toLowerCase();
}

/* tied replies have no single target */
export function findQuotedReply(
  replies: readonly ReplyRef[],
  quote: string,
): { blockId: string; ordinal: number } | null {
  const start = squash(quote).slice(0, START_CHARS);

  if (start === "") {
    return null;
  }

  const hits = replies.filter((each) => squash(each.text).includes(start));
  const [only] = hits;

  if (hits.length !== 1 || !only) {
    return null;
  }

  return { blockId: only.blockId, ordinal: only.ordinal };
}
