import { useQuery } from "@tanstack/react-query";

import type { ApiResult } from "../api/zenro-api.ts";
import { failureMessage } from "../api/zenro-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { AppSession } from "../app/app-session.ts";
import type { GitStatusReply } from "../contract/git-status-contract.ts";
import { gitRefreshKey, gitStatusKey } from "../environments/env-query-keys.ts";

/* the fetch repeats this often while the bar is visible */
export const REFRESH_MS = 5 * 60_000;

async function unwrap(
  session: AppSession,
  result: ApiResult<GitStatusReply>,
): Promise<GitStatusReply> {
  if (result.kind === "ok") {
    return result.value;
  }

  throw new Error(failureMessage(result, session.reportUnauthorized));
}

export function gitStatusQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: gitStatusKey(session.environment.key, conversationId),
    queryFn: async () => unwrap(session, await session.api.gitStatus(conversationId)),
  };
}

export function gitRefreshQuery(session: AppSession, conversationId: string) {
  return {
    queryKey: gitRefreshKey(session.environment.key, conversationId),
    queryFn: async () => unwrap(session, await session.api.gitRefresh(conversationId)),
    refetchInterval: REFRESH_MS,
    staleTime: REFRESH_MS,
  };
}

/* local fields from the fast read; PR and fetch from the slow one */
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

/* the refresh query mounts only while the bar does, so a hidden bar costs nothing */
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
