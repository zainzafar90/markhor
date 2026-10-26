import type { QueryClient, UseQueryOptions } from "@tanstack/react-query";

import { failureMessage, type ApiResult } from "../api/zenro-api.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AgentCliList, AgentUpdateView } from "../contract/agent-cli-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import { familyKey } from "../environments/env-query-keys.ts";

/* while an update runs the page asks this often; never otherwise */
export const UPDATE_POLL_MS = 300;

async function value<T>(session: AppSession, call: Promise<ApiResult<T>>): Promise<T> {
  const result = await call;

  if (result.kind !== "ok") {
    throw new Error(failureMessage(result, session.reportUnauthorized));
  }

  return result.value;
}

export function agentsKey(envKey: string): readonly unknown[] {
  return familyKey(envKey, "agents");
}

export function agentUpdateKey(envKey: string, harness: Harness): readonly unknown[] {
  return [...agentsKey(envKey), "update", harness];
}

/* opening the page asks the server, which answers from its cache */
export function agentsQuery(session: AppSession): UseQueryOptions<AgentCliList> {
  return {
    queryKey: [...agentsKey(session.environment.key), "list"],
    queryFn: () => value(session, session.api.listAgents(false)),
    refetchOnWindowFocus: false,
    staleTime: 0,
  };
}

export function agentUpdateQuery(
  session: AppSession,
  harness: Harness,
  following: boolean,
  onEnded: () => void,
): UseQueryOptions<AgentUpdateView> {
  return {
    queryKey: agentUpdateKey(session.environment.key, harness),
    queryFn: async () => {
      const update = await value(session, session.api.getAgentUpdate(harness));

      if (update.outcome !== "running") {
        onEnded();
      }

      return update;
    },
    enabled: following,
    refetchInterval: (query) => {
      if (query.state.status === "error") {
        return false;
      }

      const data = query.state.data;

      return data === undefined || data.outcome === "running" ? UPDATE_POLL_MS : false;
    },
    refetchOnWindowFocus: false,
    gcTime: 0,
  };
}

/* Refresh: new probes, written straight into the list */
export async function refreshAgents(session: AppSession, client: QueryClient): Promise<void> {
  const fresh = await value(session, session.api.listAgents(true));

  client.setQueryData([...agentsKey(session.environment.key), "list"], fresh);
}

export function invalidateAgents(client: QueryClient, envKey: string): Promise<void> {
  return client.invalidateQueries({ queryKey: [...agentsKey(envKey), "list"] });
}
