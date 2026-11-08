import { useQuery } from "@tanstack/react-query";

import { useAppSession } from "../app/app-context.tsx";
import type { ImportInfo } from "../contract/transfer/session-import-contract.ts";
import { importStatusQuery } from "./import-status-queries.ts";

/* null: born in Markhor, or not known yet */
export function useImportStatus(conversationId: string): ImportInfo | null {
  const session = useAppSession();
  const query = useQuery(importStatusQuery(session, conversationId));

  return query.data?.import ?? null;
}
