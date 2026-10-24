import { useSyncExternalStore } from "react";

import type { Block } from "../contract/block-contract.ts";
import type { TranscriptPhase } from "./transcript-phase.ts";
import type { RunRecovery } from "./transcript-recovery.ts";
import type { TranscriptStore } from "./transcript-store.ts";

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

export function useHasBlock(store: TranscriptStore, blockId: string): boolean {
  return useSyncExternalStore(
    store.blocks.subscribeOrder,
    () => store.blocks.get(blockId) !== undefined,
  );
}

export function useRecovery(store: TranscriptStore, commandId: string): RunRecovery | undefined {
  return useSyncExternalStore(store.recovery.subscribe, () => store.recovery.forCommand(commandId));
}

export function useIsRecovered(store: TranscriptStore, blockId: string): boolean {
  return useSyncExternalStore(store.recovery.subscribe, () => store.recovery.isRecovered(blockId));
}

export function useNewestPendingApproval(store: TranscriptStore): string | null {
  return useSyncExternalStore(store.blocks.subscribeAny, store.blocks.newestPendingApproval);
}
