import { unstickBeforeJump } from "../transcript/stream/transcript-jump-intent.ts";
import type { ReadState } from "./voice-reader-types.ts";

const MARK = "data-reading";

function clear(root: ParentNode): void {
  root.querySelectorAll(`[${MARK}]`).forEach((element) => element.removeAttribute(MARK));
}

/* a visible paragraph must not stop follow */
function inView(element: Element): boolean {
  const frame = element.closest(".transcript")?.getBoundingClientRect();

  if (frame === undefined) {
    return false;
  }

  const box = element.getBoundingClientRect();

  return box.top >= frame.top && box.bottom <= frame.bottom;
}

/* off-screen paragraph means nothing to mark */
export function highlightReading(state: ReadState, root: ParentNode = document): void {
  if (state.kind !== "reading" || state.segment.blockIndex < 0) {
    clear(root);
    return;
  }

  const { blockId, blockIndex } = state.segment;
  const body = root.querySelector(`[data-block-id="${CSS.escape(blockId)}"] .markdown`);

  const paragraph = body?.children.item(blockIndex);

  if (paragraph?.hasAttribute(MARK)) {
    return;
  }

  clear(root);
  paragraph?.setAttribute(MARK, "");

  if (paragraph && !inView(paragraph)) {
    unstickBeforeJump(paragraph);
    paragraph.scrollIntoView({ block: "nearest", behavior: "instant" });
  }
}
