import { useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import { describeFailure } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import { titleProblem } from "./conversation-title.ts";
import { CONVERSATIONS_KEY } from "./use-conversations.ts";

/* resolves to an error message, or null when saved */
export type RenameTitle = (conversationId: string, title: string) => Promise<string | null>;

export function useConversationRename(): RenameTitle {
  const { api, reportUnauthorized } = useAppSession();
  const queryClient = useQueryClient();

  return useCallback(
    async (conversationId, title) => {
      const problem = titleProblem(title);

      if (problem !== null) {
        return problem;
      }

      const result = await api.renameConversation(conversationId, { title });

      if (result.kind === "ok") {
        void queryClient.invalidateQueries({ queryKey: CONVERSATIONS_KEY });
        return null;
      }

      if (result.kind === "rejected" && result.status === 401) {
        reportUnauthorized();
      }

      const reason = describeFailure(result);

      return result.kind === "unknown"
        ? `Rename may not have saved (${reason}). Try again.`
        : `Not renamed: ${reason}`;
    },
    [api, queryClient, reportUnauthorized],
  );
}
