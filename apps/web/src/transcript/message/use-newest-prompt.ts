import { useSyncExternalStore } from "react";

import type { TranscriptStore } from "../store/transcript-store.ts";

/* order changes only; streamed tokens never wake this */
export function useIsNewestPrompt(store: TranscriptStore, blockId: string): boolean {
  return useSyncExternalStore(
    store.blocks.subscribeOrder,
    () => store.blocks.newestPrompt()?.block_id === blockId,
  );
}
