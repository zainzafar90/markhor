import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { IdleCompactionReply } from "../contract/cache/idle-compaction-contract.ts";
import { idleCompactionKey } from "../environments/env-query-keys.ts";

export function idleCompactionQuery(session: AppSession) {
  return {
    queryKey: idleCompactionKey(session.environment.key),
    queryFn: (): Promise<IdleCompactionReply> => apiValue(session, session.api.getIdleCompaction()),
  };
}
