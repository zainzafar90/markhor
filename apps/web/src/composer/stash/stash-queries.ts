import type { UseQueryOptions } from "@tanstack/react-query";

import { apiValue } from "../../api/api-value.ts";
import type { AppSession } from "../../app/app-session.ts";
import type { StashList } from "../../contract/conversation/draft-stash-contract.ts";
import { envRootKey } from "../../environments/env-query-keys.ts";

export function stashQuery(session: AppSession, wanted: boolean): UseQueryOptions<StashList> {
  return {
    queryKey: [...envRootKey(session.environment.key), "stash"],
    queryFn: (): Promise<StashList> => apiValue(session, session.api.listStash()),
    enabled: wanted,
    refetchInterval: 1000,
    staleTime: 0,
    retry: false,
  };
}
