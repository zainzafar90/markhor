import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { familyKey, gitBranchesKey, gitMergeOptionsKey } from "../environments/env-query-keys.ts";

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

export function projectMergeMethodKey(envKey: string, projectId: string): readonly unknown[] {
  return [...familyKey(envKey, "project-merge-method"), projectId];
}

export function projectMergeMethodQuery(session: AppSession, projectId: string) {
  return {
    queryKey: projectMergeMethodKey(session.environment.key, projectId),
    queryFn: () => apiValue(session, session.api.getMergeMethod(projectId)),
    retry: false,
  };
}
