import type { QueryClient } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import type { ProjectAgentTools } from "../contract/agent/agent-tools-contract.ts";
import { agentToolsKey } from "./agent-tools-queries.ts";

type SaveSession = Pick<AppSession, "api" | "environment" | "reportUnauthorized">;

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export async function saveAgentTools(
  session: SaveSession,
  client: QueryClient,
  projectId: string,
  body: ProjectAgentTools,
): Promise<string | null> {
  try {
    const reply = await apiValue(session, session.api.setAgentTools(projectId, body));

    client.setQueryData(agentToolsKey(session.environment.key, projectId), reply);

    return null;
  } catch (error) {
    return messageOf(error);
  }
}
