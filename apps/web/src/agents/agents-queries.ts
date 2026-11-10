import type { QueryClient, UseQueryOptions } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { AgentCliList, AgentUpdateView } from "../contract/agent/agent-cli-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import { familyKey } from "../environments/env-query-keys.ts";

/* polls only while an update runs */
export const UPDATE_POLL_MS = 1_000;

function agentsKey(envKey: string): readonly unknown[] {
  return familyKey(envKey, "agents");
}

export function agentUpdateKey(envKey: string, harness: Harness): readonly unknown[] {
  return [...agentsKey(envKey), "update", harness];
}

export function agentsListKey(envKey: string): readonly unknown[] {
  return [...agentsKey(envKey), "list"];
}

export function agentsQuery(session: AppSession): UseQueryOptions<AgentCliList> {
  return {
    queryKey: agentsListKey(session.environment.key),
    queryFn: () => apiValue(session, session.api.listAgents(false)),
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
      const update = await apiValue(session, session.api.getAgentUpdate(harness));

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

export function agentCardQuery(session: AppSession): UseQueryOptions<AgentCliList> {
  return {
    queryKey: agentsListKey(session.environment.key),
    queryFn: () => apiValue(session, session.api.listAgents(false, "with-latest")),
    refetchOnWindowFocus: false,
    staleTime: 0,
  };
}

export async function refreshAgentCard(session: AppSession, client: QueryClient): Promise<void> {
  const fresh = await apiValue(session, session.api.listAgents(true, "with-latest"));

  client.setQueryData(agentsListKey(session.environment.key), fresh);
}

export async function refreshAgents(session: AppSession, client: QueryClient): Promise<void> {
  const fresh = await apiValue(session, session.api.listAgents(true));

  client.setQueryData(agentsListKey(session.environment.key), fresh);
}

export function invalidateAgents(client: QueryClient, envKey: string): Promise<void> {
  return client.invalidateQueries({ queryKey: agentsListKey(envKey) });
}
