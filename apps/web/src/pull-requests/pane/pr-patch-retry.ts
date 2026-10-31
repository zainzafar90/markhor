import type { QueryClient } from "@tanstack/react-query";

import { prPatchesKey } from "../../environments/env-query-keys.ts";

function failedLoad(data: unknown): boolean {
  return typeof data === "object" && data !== null && "kind" in data && data.kind === "failed";
}

/* a failed patch is cached as data for good, so Reload asks again */
export function retryFailedPatches(
  client: QueryClient,
  envKey: string,
  projectId: string,
  number: number,
): Promise<void> {
  return client.invalidateQueries({
    queryKey: prPatchesKey(envKey, projectId, number),
    predicate: (query) => failedLoad(query.state.data),
    refetchType: "active",
  });
}
