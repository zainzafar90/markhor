import { useState } from "react";

import { uuidV7 } from "../api/uuid-v7.ts";
import { describeFailure } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { selectConversation } from "../conversations/use-selected-conversation.ts";

export type ForkAction =
  | { kind: "idle" }
  | { kind: "working" }
  | { kind: "failed"; message: string };

/* the reply holds the new chat, so every device can open it at once */
export function useForkChat(
  conversationId: string,
  blockId: string,
): { action: ForkAction; start(): void } {
  const session = useAppSession();
  const [action, setAction] = useState<ForkAction>({ kind: "idle" });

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
