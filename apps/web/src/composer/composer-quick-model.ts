import { useSyncExternalStore } from "react";

import type { Block } from "../contract/block-contract.ts";
import type { TranscriptStore } from "../transcript/transcript-store.ts";

/* newest first: a chat that has replied finds one at once */
export function hasAgentReply(
  order: readonly string[],
  get: (blockId: string) => Block | undefined,
): boolean {
  for (let index = order.length - 1; index >= 0; index -= 1) {
    const id = order[index];

    if (id !== undefined && get(id)?.kind === "assistant_text") {
      return true;
    }
  }

  return false;
}

export function useAgentReply(store: TranscriptStore): boolean {
  return useSyncExternalStore(store.blocks.subscribeAny, () =>
    hasAgentReply(store.blocks.order(), store.blocks.get),
  );
}
