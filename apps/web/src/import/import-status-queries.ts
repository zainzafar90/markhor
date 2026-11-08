import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { ImportStatusReply } from "../contract/transfer/session-import-contract.ts";
import { importStatusKey } from "../environments/env-query-keys.ts";

/* terminal check is advice; focus refreshes it */
const RECHECK_MS = 15_000;

export function importStatusQuery(
  session: AppSession,
  conversationId: string,
): {
  queryKey: readonly unknown[];
  queryFn: () => Promise<ImportStatusReply>;
  staleTime: number;
  refetchOnWindowFocus: boolean;
  refetchOnMount: boolean;
} {
  return {
    queryKey: importStatusKey(session.environment.key, conversationId),
    queryFn: (): Promise<ImportStatusReply> =>
      apiValue(session, session.api.getImportStatus(conversationId)),
    staleTime: RECHECK_MS,
    refetchOnWindowFocus: true,
    /* chat open seeds it */
    refetchOnMount: false,
  };
}
