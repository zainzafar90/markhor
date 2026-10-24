import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import type { Harness } from "../contract/harness-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import { useAppSession } from "../app/app-context.tsx";
import { createConversation } from "./conversation-create.ts";
import { CONVERSATIONS_KEY } from "./use-conversations.ts";

export type CreationState =
  | { kind: "creating"; harness: Harness | null }
  | { kind: "failed"; harness: Harness | null; message: string };

export type ConversationCreator = {
  creations: ReadonlyMap<string, CreationState>;
  create(harness: Harness | null): string;
  retry(conversationId: string): void;
};

export function useConversationCreator(): ConversationCreator {
  const session = useAppSession();
  const queryClient = useQueryClient();
  const [creations, setCreations] = useState<ReadonlyMap<string, CreationState>>(new Map());

  const run = useCallback(
    (conversationId: string, harness: Harness | null) => {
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

      set({ kind: "creating", harness });
      void createConversation(session.api, conversationId, harness).then(async (outcome) => {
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
          harness,
          message: outcome.kind === "failed" ? outcome.message : "Not authorized",
        });
      });
    },
    [queryClient, session],
  );

  const create = useCallback(
    (harness: Harness | null) => {
      const conversationId = uuidV7();

      run(conversationId, harness);
      return conversationId;
    },
    [run],
  );

  /* retries must resend the same harness */
  const retry = useCallback(
    (conversationId: string) => run(conversationId, creations.get(conversationId)?.harness ?? null),
    [creations, run],
  );

  return { creations, create, retry };
}
