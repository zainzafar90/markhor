import { useQuery } from "@tanstack/react-query";

import { failureMessage } from "../api/markhor-api.ts";
import { useAppSession } from "../app/app-context.tsx";
import type { ImportInfo, ImportStatusReply } from "../contract/session-import-contract.ts";
import { importStatusKey } from "../environments/env-query-keys.ts";

/* the terminal check is advice; a fresh look each little while */
const RECHECK_MS = 15_000;

/* null: born in Markhor, or not known yet */
export function useImportStatus(conversationId: string): ImportInfo | null {
  const session = useAppSession();
  const query = useQuery({
    queryKey: importStatusKey(session.environment.key, conversationId),
    queryFn: async (): Promise<ImportStatusReply> => {
      const result = await session.api.getImportStatus(conversationId);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
    staleTime: RECHECK_MS,
    refetchInterval: (current) => (current.state.data?.import ? RECHECK_MS : false),
    refetchOnWindowFocus: true,
  });

  return query.data?.import ?? null;
}
