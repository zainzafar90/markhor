import type { QueryClient } from "@tanstack/react-query";

import { prPatchesKey } from "../../environments/env-query-keys.ts";

function failedLoad(data: unknown): boolean {
  return typeof data === "object" && data !== null && "kind" in data && data.kind === "failed";
}

/* failed patches cache as data; Reload re-asks */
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
