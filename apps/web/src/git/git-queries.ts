import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { gitBranchesKey, gitMergeOptionsKey } from "../environments/env-query-keys.ts";

export function gitBranchesQuery(session: AppSession, conversationId: string, q: string) {
  return {
    queryKey: gitBranchesKey(session.environment.key, conversationId, q),
    queryFn: () => apiValue(session, session.api.gitBranches(conversationId, q)),
  };
}

export function gitMergeOptionsQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: gitMergeOptionsKey(session.environment.key, conversationId),
    queryFn: () => apiValue(session, session.api.gitMergeOptions(conversationId)),
    retry: false,
  };
}
