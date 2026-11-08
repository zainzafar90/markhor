import { useSyncExternalStore } from "react";

import type { Block, QueueSkipReason } from "../../contract/run/block-contract.ts";
import type { TranscriptPhase } from "../run/transcript-phase.ts";
import type { TranscriptStore } from "../store/transcript-store.ts";

export function useBlock(store: TranscriptStore, blockId: string): Block | undefined {
  return useSyncExternalStore(
    (listener) => store.blocks.subscribeBlock(blockId, listener),
    () => store.blocks.get(blockId),
  );
}

export function useBlockOrder(store: TranscriptStore): readonly string[] {
  return useSyncExternalStore(store.blocks.subscribeOrder, store.blocks.order);
}

export function useTranscriptPhase(store: TranscriptStore): TranscriptPhase {
  return useSyncExternalStore(store.subscribePhase, store.phase);
}

export function useActiveRunId(store: TranscriptStore): string | null {
  return useSyncExternalStore(store.blocks.subscribeAny, store.activeRunId);
}

export function useChatPageSettled(store: TranscriptStore): boolean {
  const phase = useTranscriptPhase(store);

  return phase.kind === "ready" || phase.kind === "error";
}

export function useQueueSkip(store: TranscriptStore): QueueSkipReason | null {
  return useSyncExternalStore(store.subscribePhase, store.queueSkip);
}

export function useHasBlock(store: TranscriptStore, blockId: string): boolean {
  return useSyncExternalStore(
    store.blocks.subscribeOrder,
    () => store.blocks.get(blockId) !== undefined,
  );
}

export function useNewestAwaiting(store: TranscriptStore): string | null {
  return useSyncExternalStore(store.blocks.subscribeAny, store.blocks.newestAwaiting);
}

export function useOldestAwaiting(store: TranscriptStore): string | null {
  return useSyncExternalStore(store.blocks.subscribeAny, store.blocks.oldestAwaiting);
}

function subscribeShown(store: TranscriptStore, listener: () => void): () => void {
  const stopPhase = store.subscribePhase(listener);
  const stopBlocks = store.blocks.subscribeAny(listener);

  return () => {
    stopPhase();
    stopBlocks();
  };
}

/* journal point on screen; null when not shown */
export function useShownSeq(store: TranscriptStore): number | null {
  return useSyncExternalStore(
    (listener) => subscribeShown(store, listener),
    () => {
      const phase = store.phase();

      return phase.kind === "ready" && phase.window === "latest" ? store.appliedSeq() : null;
    },
  );
}
