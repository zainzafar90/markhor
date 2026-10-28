import { useQuery } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import { failureMessage } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { ChatRow } from "../conversations/sidebar-chat-rows.ts";
import { chatKey } from "../environments/env-query-keys.ts";
import { NO_EXTRAS } from "../send/send-entry.ts";
import { pendingAsk, type DeckAsk } from "./deck-ask.ts";
import { lastExchange, type Exchange } from "./deck-peek-model.ts";

const peekKey = chatKey("deck-peek");

export type PeekData = { exchange: Exchange; ask: DeckAsk | null };

/* one blocks fetch per open peek */
export function usePeekData(row: ChatRow): PeekData | null {
  const session = useAppSession();
  const query = useQuery({
    queryKey: [...peekKey(row.envKey, row.id), row.lastActivityAt],
    staleTime: Number.POSITIVE_INFINITY,
    queryFn: async (): Promise<PeekData> => {
      const result = await session.api.getBlocks(row.id, null);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      const { blocks } = result.value;

      return { exchange: lastExchange(blocks), ask: pendingAsk(blocks) };
    },
  });

  return query.data ?? null;
}

export type ReplyState = { kind: "idle" } | { kind: "sent" } | { kind: "failed"; message: string };

/* the composer's own queue, for a chat that is not open */
export function usePeekReply(conversationId: string): {
  state: ReplyState;
  send(text: string): void;
} {
  const { outbox, sync } = useAppSession();
  const [state, setState] = useState<ReplyState>({ kind: "idle" });

  const send = useCallback(
    (text: string): void => {
      const environment = sync.snapshot().environment;

      if (environment === null) {
        setState({ kind: "failed", message: "Not sent: still connecting. Try again in a moment." });
        return;
      }

      try {
        outbox.send(conversationId, text, environment.environment_id, null, NO_EXTRAS);
        setState({ kind: "sent" });
      } catch (failure) {
        console.error("zenro: could not save the peek reply before posting", failure);
        setState({ kind: "failed", message: "Not sent: this browser could not save it first." });
      }
    },
    [conversationId, outbox, sync],
  );

  return { state, send };
}
