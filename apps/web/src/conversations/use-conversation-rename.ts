import { useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import { describeFailure } from "../api/markhor-api.ts";
import { conversationsKey } from "../environments/env-query-keys.ts";
import { sessionFor, useEnvironments } from "../environments/environments-context.tsx";
import { markChatSent } from "./empty-chat-record.ts";
import { titleProblem } from "./conversation-title.ts";

/* resolves to an error message, null if saved */
export type RenameTitle = (
  envKey: string,
  conversationId: string,
  title: string,
) => Promise<string | null>;

export function useConversationRename(): RenameTitle {
  const environments = useEnvironments();
  const queryClient = useQueryClient();

  return useCallback(
    async (envKey, conversationId, title) => {
      const problem = titleProblem(title);
      const session = sessionFor(environments, envKey);

      if (problem !== null) {
        return problem;
      }

      if (!session) {
        return "Not renamed: that server is no longer paired.";
      }

      const result = await session.api.renameConversation(conversationId, { title });

      if (result.kind === "ok") {
        markChatSent(conversationId);
        void queryClient.invalidateQueries({ queryKey: conversationsKey(envKey) });
        return null;
      }

      if (result.kind === "rejected" && result.status === 401) {
        session.reportUnauthorized();
      }

      const reason = describeFailure(result);

      return result.kind === "unknown"
        ? `Rename may not have saved (${reason}). Try again.`
        : `Not renamed: ${reason}`;
    },
    [environments, queryClient],
  );
}
