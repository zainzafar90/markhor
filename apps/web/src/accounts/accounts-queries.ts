import type { QueryClient, UseQueryOptions } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AccountList } from "../contract/agent/account-contract.ts";
import { familyKey } from "../environments/env-query-keys.ts";

export function accountsKey(envKey: string): readonly unknown[] {
  return familyKey(envKey, "accounts");
}

/* probes are cached on the server; the list is cheap */
export function accountsQuery(session: AppSession): UseQueryOptions<AccountList> {
  return {
    queryKey: [...accountsKey(session.environment.key), "list"],
    queryFn: () => apiValue(session, session.api.listAccounts(false)),
    refetchOnWindowFocus: false,
    staleTime: 30_000,
  };
}

export async function refreshAccounts(session: AppSession, client: QueryClient): Promise<void> {
  await client.cancelQueries({
    queryKey: [...accountsKey(session.environment.key), "list"],
    exact: true,
  });

  await client.fetchQuery({
    queryKey: [...accountsKey(session.environment.key), "list"],
    queryFn: () => apiValue(session, session.api.listAccounts(true)),
    staleTime: 0,
  });
}

export function invalidateAccounts(client: QueryClient, envKey: string): Promise<void> {
  return client.invalidateQueries({ queryKey: accountsKey(envKey) });
}
