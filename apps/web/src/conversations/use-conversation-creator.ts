import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import { uuidV7 } from "../api/uuid-v7.ts";
import { useAppSession } from "../app/app-context.tsx";
import { createConversation } from "./conversation-create.ts";
import { CONVERSATIONS_KEY } from "./use-conversations.ts";

export type CreationState = { kind: "creating" } | { kind: "failed"; message: string };

export type ConversationCreator = {
  creations: ReadonlyMap<string, CreationState>;
  create(): string;
  retry(conversationId: string): void;
};

export function useConversationCreator(): ConversationCreator {
  const session = useAppSession();
  const queryClient = useQueryClient();
  const [creations, setCreations] = useState<ReadonlyMap<string, CreationState>>(new Map());

  const run = useCallback(
    (conversationId: string) => {
      const set = (state: CreationState | null): void =>
        setCreations((current) => {
          const next = new Map(current);

          if (state === null) {
            next.delete(conversationId);
          } else {
            next.set(conversationId, state);
          }

          return next;
        });

      set({ kind: "creating" });
      void createConversation(session.api, conversationId).then(async (outcome) => {
        if (outcome.kind === "created") {
          await queryClient.invalidateQueries({ queryKey: CONVERSATIONS_KEY });
          set(null);
          return;
        }

        if (outcome.kind === "unauthorized") {
          session.reportUnauthorized();
        }

        set({
          kind: "failed",
          message: outcome.kind === "failed" ? outcome.message : "Not authorized",
        });
      });
    },
    [queryClient, session],
  );

  const create = useCallback(() => {
    const conversationId = uuidV7();

    run(conversationId);
    return conversationId;
  }, [run]);

  return { creations, create, retry: run };
}
