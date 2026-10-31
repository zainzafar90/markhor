import { useQueryClient, type QueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import { failureMessage } from "../api/markhor-api.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import type { MarkChange } from "../contract/conversation/conversation-marks-contract.ts";
import { conversationsKey } from "../environments/env-query-keys.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { applyMark } from "./chat-marks.ts";

/* resolves true once the server saved it */
export type ChatMarker = (
  envKey: string,
  conversationId: string,
  change: MarkChange,
) => Promise<boolean>;

function patchMarks(
  queryClient: QueryClient,
  envKey: string,
  conversationId: string,
  change: MarkChange,
): void {
  queryClient.setQueryData<ConversationSummary[]>(conversationsKey(envKey), (chats) =>
    chats?.map((chat) =>
      chat.conversation_id === conversationId
        ? { ...chat, marks: applyMark(chat.marks, change, chat.output_seq) }
        : chat,
    ),
  );
}

/* instant row; its event or a failure refetches */
export function useChatMarks(): ChatMarker {
  const environments = useEnvironments();
  const queryClient = useQueryClient();

  return useCallback(
    (envKey, conversationId, change) => {
      const session = sessionFor(environments, envKey);
      const queryKey = conversationsKey(envKey);

      if (!session) {
        console.warn("markhor: chat mark skipped; server no longer paired", { envKey });
        return Promise.resolve(false);
      }

      void queryClient.cancelQueries({ queryKey });
      patchMarks(queryClient, envKey, conversationId, change);
      return session.api.markConversation(conversationId, change).then((result) => {
        if (result.kind === "ok") {
          return true;
        }

        console.warn("markhor: chat mark not saved", {
          mark: change.mark,
          reason: failureMessage(result, session.reportUnauthorized),
        });
        void queryClient.invalidateQueries({ queryKey });
        return false;
      });
    },
    [environments, queryClient],
  );
}
