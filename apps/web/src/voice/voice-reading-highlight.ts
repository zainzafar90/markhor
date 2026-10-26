import type { ReadState } from "./voice-reader-types.ts";

const MARK = "data-reading";

function clear(root: ParentNode): void {
  root.querySelectorAll(`[${MARK}]`).forEach((element) => element.removeAttribute(MARK));
}

/* the paragraph being read; not on screen means nothing to mark */
export function highlightReading(state: ReadState, root: ParentNode = document): void {
  clear(root);

  if (state.kind !== "reading" || state.segment.blockIndex < 0) {
    return;
  }

  const { blockId, blockIndex } = state.segment;
  const body = root.querySelector(`[data-block-id="${CSS.escape(blockId)}"] .markdown`);

  body?.children.item(blockIndex)?.setAttribute(MARK, "");
}
