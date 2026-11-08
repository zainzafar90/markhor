import type { QueryClient, UseQueryOptions } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AccountList } from "../contract/agent/account-contract.ts";
import { familyKey } from "../environments/env-query-keys.ts";

function accountsKey(envKey: string): readonly unknown[] {
  return familyKey(envKey, "accounts");
}

function listKey(session: AppSession): readonly unknown[] {
  return [...accountsKey(session.environment.key), "list"];
}

/* one held request; no timer */
async function settleOnce(
  session: AppSession,
  client: QueryClient,
  first: AccountList,
): Promise<void> {
  try {
    const settled = await apiValue(session, session.api.settleAccounts());

    if (client.getQueryData(listKey(session)) === first) {
      client.setQueryData(listKey(session), settled);
    }
  } catch (error) {
    console.warn("markhor: account sign-in checks not settled", error);
  }
}

/* server caches probes; the list is cheap */
export function accountsQuery(session: AppSession): UseQueryOptions<AccountList> {
  return {
    queryKey: listKey(session),
    queryFn: async ({ client }) => {
      const list = await apiValue(session, session.api.listAccounts(false));

      if (list.accounts.some((account) => account.sign_in === "unknown")) {
        void settleOnce(session, client, list);
      }

      return list;
    },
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
