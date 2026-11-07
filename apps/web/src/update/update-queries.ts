import type { UseQueryOptions } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { UpdateStatus } from "../contract/workspace/update-contract.ts";
import { familyKey } from "../environments/env-query-keys.ts";
import { isInstalling } from "./update-notice-model.ts";

/* the server checks daily; this only follows it */
const IDLE_REFRESH_MS = 30 * 60_000;
/* polls through the restart until it answers */
export const INSTALL_POLL_MS = 2_000;

export function updateKey(envKey: string): readonly unknown[] {
  return familyKey(envKey, "update");
}

export function updateQuery(session: AppSession): UseQueryOptions<UpdateStatus> {
  return {
    queryKey: updateKey(session.environment.key),
    queryFn: () => apiValue(session, session.api.getUpdate()),
    staleTime: INSTALL_POLL_MS,
    retry: false,
    refetchInterval: (query) =>
      isInstalling(query.state.data) ? INSTALL_POLL_MS : IDLE_REFRESH_MS,
  };
}
