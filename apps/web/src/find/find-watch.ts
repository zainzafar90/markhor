import type { BlockIndex } from "../transcript/store/transcript-blocks.ts";

/* one recount per burst of block changes; returns the unsubscribe */
export function watchBlocks(
  blocks: BlockIndex,
  onChange: () => void,
  onRewound: () => void,
): () => void {
  let queued = false;
  const stops = [
    blocks.subscribeAny(() => {
      if (!queued) {
        queued = true;
        queueMicrotask(() => {
          queued = false;
          onChange();
        });
      }
    }),
    blocks.subscribeRewound(onRewound),
  ];

  return () => stops.forEach((stop) => stop());
}
