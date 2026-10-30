import type { UseQueryOptions } from "@tanstack/react-query";

import { failureMessage } from "../../api/markhor-api.ts";
import type { AppSession } from "../../app/app-session.ts";
import type { StashList } from "../../contract/draft-stash-contract.ts";
import { envRootKey } from "../../environments/env-query-keys.ts";

export function stashQuery(session: AppSession, wanted: boolean): UseQueryOptions<StashList> {
  return {
    queryKey: [...envRootKey(session.environment.key), "stash"],
    queryFn: async (): Promise<StashList> => {
      const result = await session.api.listStash();

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
    enabled: wanted,
    refetchInterval: 1000,
    staleTime: 0,
    retry: false,
  };
}
