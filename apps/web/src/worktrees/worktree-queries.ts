import { failureMessage, type ApiResult } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import { familyKey } from "../environments/env-query-keys.ts";

export function worktreeSettingsKey(envKey: string): readonly unknown[] {
  return familyKey(envKey, "worktree-settings");
}

function valueOf<T>(session: AppSession, result: ApiResult<T>): T {
  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}

/* cached 30 s; opening the picker refreshes in the background */
export function basesQuery(session: AppSession, projectId: string) {
  return {
    queryKey: [...familyKey(session.environment.key, "worktree-bases"), projectId],
    staleTime: 30_000,
    queryFn: async () => valueOf(session, await session.api.listBases(projectId)),
  };
}

export function reusableQuery(session: AppSession, projectId: string) {
  return {
    queryKey: [...familyKey(session.environment.key, "worktree-reusable"), projectId],
    queryFn: async () => valueOf(session, await session.api.listReusableWorktrees(projectId)),
  };
}

export function worktreeSettingsQuery(session: AppSession) {
  return {
    queryKey: worktreeSettingsKey(session.environment.key),
    retry: false,
    queryFn: async () => valueOf(session, await session.api.getWorktreeSettings()),
  };
}

export function envCopyQuery(session: AppSession, projectId: string) {
  return {
    queryKey: [...familyKey(session.environment.key, "worktree-env-copy"), projectId],
    retry: false,
    queryFn: async () => valueOf(session, await session.api.getEnvCopy(projectId)),
  };
}

export function newChatsQuery(session: AppSession, projectId: string) {
  return {
    queryKey: [...familyKey(session.environment.key, "new-chats"), projectId],
    retry: false,
    queryFn: async () => valueOf(session, await session.api.getNewChats(projectId)),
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
    queryFn: async () => valueOf(session, await session.api.getWorktreeSetup(conversationId)),
  };
}
