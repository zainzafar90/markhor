import { useState } from "react";

import { uuidV7 } from "../api/uuid-v7.ts";
import { describeFailure } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { selectConversation } from "../conversations/use-selected-conversation.ts";
import type { ChatActionState } from "./chat-action-state.ts";

/* the reply holds the new chat, so every device can open it at once */
export function useForkChat(
  conversationId: string,
  blockId: string,
): { action: ChatActionState; start(): void } {
  const session = useAppSession();
  const [action, setAction] = useState<ChatActionState>({ kind: "idle" });

  async function start(): Promise<void> {
    setAction({ kind: "working" });

    const result = await session.api.forkChat(conversationId, {
      conversation_id: uuidV7(),
      block_id: blockId,
    });

    if (result.kind !== "ok") {
      setAction({ kind: "failed", message: describeFailure(result) });
      return;
    }

    setAction({ kind: "idle" });
    selectConversation(result.value.created.conversation_id);
  }

  return {
    action,
    start: () => {
      if (action.kind !== "working") {
        void start();
      }
    },
  };
}
