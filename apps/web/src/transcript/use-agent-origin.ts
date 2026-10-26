import { useCallback, useSyncExternalStore } from "react";

import { useConversations } from "../conversations/use-conversations.ts";
import { isOpeningMessage, originHint } from "./transcript-agent-origin.ts";
import type { TranscriptStore } from "./transcript-store.ts";

function ignore(): () => void {
  return () => undefined;
}

function never(): boolean {
  return false;
}

function useOpening(store: TranscriptStore, blockId: string, watch: boolean): boolean {
  const subscribe = useCallback(
    (listener: () => void) => {
      const stopOrder = store.blocks.subscribeOrder(listener);
      const stopPhase = store.subscribePhase(listener);

      return () => {
        stopOrder();
        stopPhase();
      };
    },
    [store],
  );
  const read = useCallback(() => {
    const phase = store.phase();

    return isOpeningMessage(
      store.blocks.order(),
      store.blocks.get,
      { hasOlder: phase.kind !== "ready" || phase.hasOlder },
      blockId,
    );
  }, [store, blockId]);

  return useSyncExternalStore(watch ? subscribe : ignore, watch ? read : never);
}

/* null unless this is the opening message of an agent-started chat */
export function useAgentOrigin(store: TranscriptStore, blockId: string): string | null {
  const chats = useConversations().data;
  const startedBy = chats?.find(
    (chat) => chat.conversation_id === store.conversationId,
  )?.started_by;
  const opening = useOpening(store, blockId, startedBy !== undefined);

  if (!opening || chats === undefined || startedBy === undefined) {
    return null;
  }

  return originHint(startedBy, chats);
}
