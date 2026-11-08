import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { familyKey } from "../environments/env-query-keys.ts";

function worktreeSettingsKey(envKey: string): readonly unknown[] {
  return familyKey(envKey, "worktree-settings");
}

/* cached 30 s; picker open refreshes in background */
export function basesQuery(session: AppSession, projectId: string) {
  return {
    queryKey: [...familyKey(session.environment.key, "worktree-bases"), projectId],
    staleTime: 30_000,
    queryFn: () => apiValue(session, session.api.listBases(projectId)),
  };
}

export function reusableQuery(session: AppSession, projectId: string) {
  return {
    queryKey: [...familyKey(session.environment.key, "worktree-reusable"), projectId],
    queryFn: () => apiValue(session, session.api.listReusableWorktrees(projectId)),
  };
}

export function worktreeSettingsQuery(session: AppSession) {
  return {
    queryKey: worktreeSettingsKey(session.environment.key),
    retry: false,
    queryFn: () => apiValue(session, session.api.getWorktreeSettings()),
  };
}

export function envCopyQuery(session: AppSession, projectId: string) {
  return {
    queryKey: [...familyKey(session.environment.key, "worktree-env-copy"), projectId],
    retry: false,
    queryFn: () => apiValue(session, session.api.getEnvCopy(projectId)),
  };
}

export function newChatsKey(envKey: string, projectId: string): readonly unknown[] {
  return [...familyKey(envKey, "new-chats"), projectId];
}

export function newChatsQuery(session: AppSession, projectId: string) {
  return {
    queryKey: newChatsKey(session.environment.key, projectId),
    retry: false,
    queryFn: () => apiValue(session, session.api.getNewChats(projectId)),
  };
}

const SETUP_POLL_MS = 1_000;

/* polls only while a stage runs */
export function setupQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: [...familyKey(session.environment.key, "worktree-setup"), conversationId],
    refetchInterval: (query: {
      state: { data?: { steps: readonly { status: string }[] } };
    }): number | false =>
      query.state.data?.steps.some((step) => step.status === "running" || step.status === "pending")
        ? SETUP_POLL_MS
        : false,
    queryFn: () => apiValue(session, session.api.getWorktreeSetup(conversationId)),
  };
}
