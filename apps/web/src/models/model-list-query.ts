import type { QueryClient } from "@tanstack/react-query";

import type { Harness } from "../contract/harness-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";

/* the server holds lists for 10 minutes */
export const LIST_FRESH_MS = 10 * 60 * 1000;

export function modelListKey(envKey: string, harness: Harness): readonly unknown[] {
  return [...envRootKey(envKey), "models", harness];
}

/* never asked: enabling the query asks */
export function refreshModelList(client: QueryClient, key: readonly unknown[]): void {
  const query = client.getQueryCache().find({ queryKey: key, exact: true });

  if (!query) {
    return;
  }

  if (query.state.status === "error" || query.isStaleByTime(LIST_FRESH_MS)) {
    void client.refetchQueries({ queryKey: key, exact: true });
  }
}
