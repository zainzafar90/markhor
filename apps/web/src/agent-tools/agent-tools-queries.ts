import type { UseQueryOptions } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { ProjectAgentToolsReply } from "../contract/agent/agent-tools-contract.ts";
import { familyKey } from "../environments/env-query-keys.ts";

export function agentToolsKey(envKey: string, projectId: string): readonly unknown[] {
  return [...familyKey(envKey, "agent-tools"), projectId];
}

export function agentToolsQuery(
  session: AppSession,
  projectId: string,
): UseQueryOptions<ProjectAgentToolsReply> {
  return {
    queryKey: agentToolsKey(session.environment.key, projectId),
    queryFn: () => apiValue(session, session.api.getAgentTools(projectId)),
  };
}
