import { useQuery } from "@tanstack/react-query";

import { apiValue } from "../../api/api-value.ts";
import { useAppSession } from "../../app/app-context.tsx";
import type { AgentCommandsReply } from "../../contract/agent/agent-commands-contract.ts";
import { agentCommandsKey } from "../../environments/env-query-keys.ts";
import { agentCommandList, type AgentCommandList } from "./agent-command-list.ts";

export type { AgentCommandList } from "./agent-command-list.ts";

/* server caches as long; folder change refetches */
const FRESH_MS = 5 * 60_000;

/* markhor rows never wait on this read */
export function useAgentCommands(conversationId: string, folder: string): AgentCommandList {
  const session = useAppSession();
  const query = useQuery({
    queryKey: [...agentCommandsKey(session.environment.key, conversationId), folder],
    queryFn: (): Promise<AgentCommandsReply> =>
      apiValue(session, session.api.listAgentCommands(conversationId)),
    staleTime: FRESH_MS,
    retry: false,
  });
  return agentCommandList(query.data, query.error);
}
