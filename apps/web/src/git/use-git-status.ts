import { useQuery } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { AppSession } from "../app/app-session.ts";
import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import { gitRefreshKey, gitStatusKey } from "../environments/env-query-keys.ts";

export const REFRESH_MS = 5 * 60_000;

export function gitStatusQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: gitStatusKey(session.environment.key, conversationId),
    queryFn: () => apiValue(session, session.api.gitStatus(conversationId)),
  };
}

export function gitRefreshQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: gitRefreshKey(session.environment.key, conversationId),
    queryFn: () => apiValue(session, session.api.gitRefresh(conversationId)),
    refetchInterval: REFRESH_MS,
    staleTime: REFRESH_MS,
  };
}

/* local fields from fast read; PR from slow */
export function mergeStatus(
  local: GitStatusReply,
  refreshed: GitStatusReply | undefined,
): GitStatusReply {
  if (refreshed === undefined) {
    return local;
  }

  return {
    ...local,
    pr: refreshed.pr ?? local.pr,
    pr_unavailable: refreshed.pr_unavailable,
    fetch: refreshed.fetch,
  };
}

export type GitBar = {
  status: GitStatusReply | null;
  error: string | null;
  /* when the shown data was read, ms */
  updatedAt: number;
  loading: boolean;
};

/* refresh query mounts with bar; hidden costs nothing */
export function useGitStatus(conversationId: string, enabled: boolean): GitBar {
  const session = useAppSession();
  const local = useQuery({ ...gitStatusQuery(session, conversationId), enabled });
  const refreshed = useQuery({
    ...gitRefreshQuery(session, conversationId),
    enabled: enabled && local.isSuccess,
    refetchIntervalInBackground: false,
  });

  return {
    status: local.data === undefined ? null : mergeStatus(local.data, refreshed.data),
    error: local.error?.message ?? null,
    updatedAt: local.dataUpdatedAt,
    loading: local.isPending && enabled,
  };
}
