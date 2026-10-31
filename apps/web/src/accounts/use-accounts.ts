import { useQuery } from "@tanstack/react-query";

import { useAppSession } from "../app/app-context.tsx";
import type { AccountView } from "../contract/agent/account-contract.ts";
import { accountsQuery } from "./accounts-queries.ts";

/* empty until the list loads; the Agents page shows load errors */
export function useAccounts(enabled: boolean): readonly AccountView[] {
  const session = useAppSession();
  const query = useQuery({ ...accountsQuery(session), enabled });

  return query.data?.accounts ?? [];
}
