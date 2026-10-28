import type { Box } from "./reply-comment-place.ts";
import { quoteFromRange } from "./reply-comment-quote.ts";

export { quoteFromRange } from "./reply-comment-quote.ts";

export type ReplySelection = { blockId: string; quote: string; box: Box };

const REPLY = ".assistant-text[data-block-id]";
function lastLineBox(range: Range): Box {
  const rects = Array.from(range.getClientRects()).filter((rect) => rect.width > 0);
  const rect = rects.at(-1) ?? range.getBoundingClientRect();

  return { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom };
}

export function replyOf(node: Node | null): Element | null {
  const element = node instanceof Element ? node : (node?.parentElement ?? null);

  return element?.closest(REPLY) ?? null;
}

/* a triple-click overshoots into the next block: clip it to the reply */
function withinReply(range: Range, reply: Element): Range | null {
  if (replyOf(range.endContainer) === reply) {
    return range;
  }

  if (range.endOffset !== 0) {
    return null;
  }

  const clipped = document.createRange();

  clipped.selectNodeContents(reply);
  clipped.setStart(range.startContainer, range.startOffset);
  return clipped;
}

/* null: not one finished reply, or nothing worth quoting */
export function replySelection(
  selection: Selection | null,
  isStreaming: (blockId: string) => boolean,
): ReplySelection | null {
  if (!selection || selection.isCollapsed || selection.rangeCount !== 1) {
    return null;
  }

  const reply = replyOf(selection.getRangeAt(0).startContainer);
  const blockId = reply?.getAttribute("data-block-id") ?? null;
  const range = reply ? withinReply(selection.getRangeAt(0), reply) : null;

  if (blockId === null || range === null || isStreaming(blockId)) {
    return null;
  }

  const quote = quoteFromRange(range);

  return quote === "" ? null : { blockId, quote, box: lastLineBox(range) };
}
