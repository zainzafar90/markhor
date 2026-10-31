import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { WarmChatsReply } from "../contract/conversation/warm-chats-contract.ts";
import { warmChatsKey } from "../environments/env-query-keys.ts";

/* idle reaping sends no event */
const WARM_REFRESH_MS = 60_000;

export function warmChatsQuery(session: AppSession) {
  return {
    queryKey: warmChatsKey(session.environment.key),
    queryFn: (): Promise<WarmChatsReply> => apiValue(session, session.api.getWarmChats()),
    staleTime: WARM_REFRESH_MS,
    refetchInterval: WARM_REFRESH_MS,
  };
}
