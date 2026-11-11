import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";

import type { Harness } from "../contract/agent/harness-contract.ts";
import { uuidV7 } from "../api/uuid-v7.ts";
import { conversationsKey } from "../environments/env-query-keys.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { finishCreate } from "../worktrees/new-chat/worktree-after-create.ts";
import { createConversation, type ChatPlacement } from "./conversation-create.ts";
import { createRefresh } from "./conversation-create-refresh.ts";
import { emptyCandidates, recordCreated, recordSettled } from "./empty-chat-record.ts";
import { findEmptyChat } from "./reusable-empty-chat.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";

export type CreationRequest = ChatPlacement & {
  envKey: string;
  harness: Harness | null;
};

export type CreationState = CreationRequest &
  ({ kind: "creating" } | { kind: "failed"; message: string });

export type ConversationCreator = {
  creations: ReadonlyMap<string, CreationState>;
  create(request: CreationRequest): string;
  /* opens an untouched empty chat in the same place, else creates */
  createOrReuse(request: CreationRequest): string;
  retry(conversationId: string): void;
};

export function useConversationCreator(): ConversationCreator {
  const environments = useEnvironments();
  const queryClient = useQueryClient();
  const [creations, setCreations] = useState<ReadonlyMap<string, CreationState>>(new Map());

  const run = useCallback(
    (conversationId: string, request: CreationRequest) => {
      const session = sessionFor(environments, request.envKey);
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

      if (!session) {
        set({ ...request, kind: "failed", message: "that server is no longer paired" });
        return;
      }

      set({ ...request, kind: "creating" });
      void createConversation(session.api, conversationId, request.harness, request).then(
        async (outcome) => {
          if (outcome.kind === "created") {
            recordSettled(conversationId);
            finishCreate(outcome.reply, request);
            await queryClient.invalidateQueries({
              predicate: createRefresh(request.envKey, request.projectId, conversationId),
            });
            set(null);
            return;
          }

          if (outcome.kind === "unauthorized") {
            session.reportUnauthorized();
          }

          set({
            ...request,
            kind: "failed",
            message: outcome.kind === "failed" ? outcome.message : "Not authorized",
          });
        },
      );
    },
    [environments, queryClient],
  );

  const create = useCallback(
    (request: CreationRequest) => {
      const conversationId = uuidV7();

      recordCreated(conversationId, request);
      run(conversationId, request);
      return conversationId;
    },
    [run],
  );

  const createOrReuse = useCallback(
    (request: CreationRequest) => {
      const chats = queryClient.getQueryData<ConversationSummary[]>(
        conversationsKey(request.envKey),
      );

      return (
        findEmptyChat(request, emptyCandidates(request.envKey, creations, chats)) ?? create(request)
      );
    },
    [create, creations, queryClient],
  );

  /* retries must resend the same request */
  const retry = useCallback(
    (conversationId: string) => {
      const previous = creations.get(conversationId);

      if (previous) {
        run(conversationId, previous);
      }
    },
    [creations, run],
  );

  return { creations, create, createOrReuse, retry };
}
