import { useCallback, useState } from "react";

import { useAppSession } from "../../app/app-context.tsx";
import { queuePeekReply, type ReplyState } from "./deck-reply-model.ts";

/* uses composer queue for chats not open */
export function usePeekReply(conversationId: string): {
  state: ReplyState;
  send(text: string): ReplyState;
} {
  const { outbox, sync } = useAppSession();
  const [state, setState] = useState<ReplyState>({ kind: "idle" });

  const send = useCallback(
    (text: string): ReplyState => {
      const outcome = queuePeekReply(
        outbox,
        sync.snapshot().environment?.environment_id ?? null,
        conversationId,
        text,
      );

      setState(outcome);
      return outcome;
    },
    [conversationId, outbox, sync],
  );

  return { state, send };
}
