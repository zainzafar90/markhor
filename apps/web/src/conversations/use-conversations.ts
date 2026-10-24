import { useQuery, type UseQueryResult } from "@tanstack/react-query";

import type { ConversationSummary } from "../contract/conversation-contract.ts";
import { describeFailure } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";

export const CONVERSATIONS_KEY = ["conversations"] as const;

export function useConversations(): UseQueryResult<ConversationSummary[]> {
  const { api } = useAppSession();

  return useQuery({
    queryKey: CONVERSATIONS_KEY,
    queryFn: async () => {
      const result = await api.listConversations();

      if (result.kind !== "ok") {
        throw new Error(describeFailure(result));
      }

      return result.value.conversations;
    },
  });
}
