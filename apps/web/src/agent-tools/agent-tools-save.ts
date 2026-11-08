import type { QueryClient } from "@tanstack/react-query";

import { apiValue } from "../api/api-value.ts";
import type { AppSession } from "../app/app-session.ts";
import { agentToolsKey } from "./agent-tools-queries.ts";

type SaveSession = Pick<AppSession, "api" | "environment" | "reportUnauthorized">;

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/* null on success; a failure leaves the cache as it was */
export async function saveAgentTools(
  session: SaveSession,
  client: QueryClient,
  projectId: string,
  enabled: boolean,
): Promise<string | null> {
  try {
    const reply = await apiValue(session, session.api.setAgentTools(projectId, { enabled }));

    client.setQueryData(agentToolsKey(session.environment.key, projectId), reply);

    return null;
  } catch (error) {
    return messageOf(error);
  }
}
