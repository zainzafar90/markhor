import { useQuery, type QueryClient, type UseQueryResult } from "@tanstack/react-query";

import type { ConversationSummary } from "../contract/conversation-contract.ts";
import { failureMessage } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { AppSession } from "../app/app-session.ts";
import { archivedKey, conversationsKey } from "../environments/env-query-keys.ts";

export function conversationsQuery(session: AppSession) {
  return {
    queryKey: conversationsKey(session.environment.key),
    /* events refresh it; a chat switch must not refetch */
    staleTime: Infinity,
    queryFn: async (): Promise<ConversationSummary[]> => {
      const result = await session.api.listConversations();

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value.conversations;
    },
  };
}

export function archivedQuery(session: AppSession) {
  return {
    queryKey: archivedKey(session.environment.key),
    queryFn: async (): Promise<ConversationSummary[]> => {
      const result = await session.api.listArchivedConversations();

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value.conversations;
    },
  };
}

export function chatTitle(queryClient: QueryClient, envKey: string, id: string): string | null {
  const chats = queryClient.getQueryData<ConversationSummary[]>(conversationsKey(envKey));

  return chats?.find((chat) => chat.conversation_id === id)?.title ?? null;
}

/* the chats of the session in context */
export function useConversations(): UseQueryResult<ConversationSummary[]> {
  return useQuery(conversationsQuery(useAppSession()));
}
