import type { QueryClient } from "@tanstack/react-query";

import type { AppSession } from "../app/app-session.ts";
import { staleKeys } from "../environments/env-invalidation.ts";

/* keeps the worktree; false means open the dialog */
export async function archiveNow(
  session: AppSession,
  queryClient: QueryClient,
  conversationId: string,
): Promise<boolean> {
  const result = await session.api.archiveConversation(conversationId, { remove_worktree: false });

  if (result.kind !== "ok") {
    console.warn("markhor: quick archive failed", result.kind);
    return false;
  }

  staleKeys(session.environment.key, null).forEach(
    (queryKey) => void queryClient.invalidateQueries({ queryKey }),
  );

  return true;
}
