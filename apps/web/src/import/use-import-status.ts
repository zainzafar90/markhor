import { useQuery } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import { useAppSession } from "../app/app-context.tsx";
import type {
  ImportInfo,
  ImportStatusReply,
} from "../contract/transfer/session-import-contract.ts";
import { importStatusKey } from "../environments/env-query-keys.ts";

/* terminal check is advice; recheck periodically */
const RECHECK_MS = 15_000;

/* null: born in Markhor, or not known yet */
export function useImportStatus(conversationId: string): ImportInfo | null {
  const session = useAppSession();
  const query = useQuery({
    queryKey: importStatusKey(session.environment.key, conversationId),
    queryFn: (): Promise<ImportStatusReply> =>
      apiValue(session, session.api.getImportStatus(conversationId)),
    staleTime: RECHECK_MS,
    refetchInterval: (current) => (current.state.data?.import ? RECHECK_MS : false),
    refetchOnWindowFocus: true,
  });

  return query.data?.import ?? null;
}
