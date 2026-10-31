import type { WorktreeList } from "../contract/git/worktree-contract.ts";
import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { worktreesKey } from "../environments/env-query-keys.ts";

const STATUS_PENDING_MS = 1_000;
const STATUS_REFRESH_MS = 5_000;

export function worktreeRefetchInterval(query: {
  state: { data?: WorktreeList; status: string };
}): number {
  if (query.state.status === "error") {
    return STATUS_REFRESH_MS;
  }

  const pending = query.state.data?.worktrees.some(
    (worktree) => worktree.uncommitted === null || worktree.unpushed === null,
  );

  return pending ? STATUS_PENDING_MS : STATUS_REFRESH_MS;
}

export function worktreesQuery(session: AppSession, projectId: string | null) {
  return {
    queryKey: worktreesKey(session.environment.key, projectId),
    refetchInterval: worktreeRefetchInterval,
    queryFn: (): Promise<WorktreeList> => apiValue(session, session.api.listWorktrees(projectId)),
  };
}
