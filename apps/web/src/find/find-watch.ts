import type { BlockIndex } from "../transcript/store/transcript-blocks.ts";

/* events the older window drops; throttled */
export type MissedSource = { watch(listener: () => void): () => void; refreshMs: number };

function watchMissed(missed: MissedSource, onMissed: () => void): () => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const stop = missed.watch(() => {
    timer ??= setTimeout(() => {
      timer = undefined;
      onMissed();
    }, missed.refreshMs);
  });

  return () => {
    clearTimeout(timer);
    stop();
  };
}

/* one recount per burst of block changes */
export function watchBlocks(
  blocks: BlockIndex,
  onChange: () => void,
  onRewound: () => void,
  missed?: MissedSource,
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

  if (missed) {
    stops.push(watchMissed(missed, onRewound));
  }

  return () => stops.forEach((stop) => stop());
}
