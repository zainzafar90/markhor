import type { QueryClient } from "@tanstack/react-query";

import type { Harness } from "../contract/agent/harness-contract.ts";
import type { AgentModels } from "../contract/agent/model-list-contract.ts";
import { envRootKey } from "../environments/env-query-keys.ts";

/* the server holds lists for 10 minutes */
export const LIST_FRESH_MS = 10 * 60 * 1000;

export function modelListKey(
  envKey: string,
  harness: Harness,
  acpAgent: string | null = null,
  project: string | null = null,
): readonly unknown[] {
  const key = [...envRootKey(envKey), "models", harness];
  const withAgent = acpAgent === null ? key : [...key, acpAgent];

  return project === null ? withAgent : [...withAgent, "project", project];
}

/* only OpenCode lists per folder */
export function listFolder(harness: Harness, project: string | null): string | null {
  return harness === "opencode" ? project : null;
}

/* a 200 can still carry a failed probe */
function probeFailed(agent: AgentModels | undefined): boolean {
  return agent !== undefined && (agent.problem !== null || agent.models === null);
}

/* never asked: enabling the query asks */
export function refreshModelList(client: QueryClient, key: readonly unknown[]): void {
  const query = client.getQueryCache().find<AgentModels>({ queryKey: key, exact: true });

  if (!query) {
    return;
  }

  const retry = query.state.status === "error" || probeFailed(query.state.data);

  /* disabled: refetches once the query is enabled */
  if (retry || query.isStaleByTime(LIST_FRESH_MS)) {
    void client.invalidateQueries({ queryKey: key, exact: true });
  }
}
