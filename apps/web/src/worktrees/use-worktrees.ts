import type { WorktreeList } from "../contract/worktree-contract.ts";
import { failureMessage } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import { worktreesKey } from "../environments/env-query-keys.ts";

/* with a project the server reconciles first */
export function worktreesQuery(session: AppSession, projectId: string | null) {
  return {
    queryKey: worktreesKey(session.environment.key, projectId),
    queryFn: async (): Promise<WorktreeList> => {
      const result = await session.api.listWorktrees(projectId);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
  };
}
