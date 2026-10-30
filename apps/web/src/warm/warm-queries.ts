import { failureMessage, type ApiResult } from "../api/markhor-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { WarmChatsReply } from "../contract/warm-chats-contract.ts";
import { warmChatsKey } from "../environments/env-query-keys.ts";

/* idle reaping sends no event */
const WARM_REFRESH_MS = 60_000;

export async function warmValue(
  session: AppSession,
  call: Promise<ApiResult<WarmChatsReply>>,
): Promise<WarmChatsReply> {
  const result = await call;

  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}

export function warmChatsQuery(session: AppSession) {
  return {
    queryKey: warmChatsKey(session.environment.key),
    queryFn: (): Promise<WarmChatsReply> => warmValue(session, session.api.getWarmChats()),
    staleTime: WARM_REFRESH_MS,
    refetchInterval: WARM_REFRESH_MS,
  };
}
