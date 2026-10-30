import { useQuery } from "@tanstack/react-query";

import { failureMessage } from "../../api/markhor-api.ts";
import { useAppSession } from "../../app/app-context.tsx";
import type { AgentCommandsReply } from "../../contract/agent-commands-contract.ts";
import { envRootKey } from "../../environments/env-query-keys.ts";
import { agentCommandList, type AgentCommandList } from "./agent-command-list.ts";

export type { AgentCommandList } from "./agent-command-list.ts";

/* the server caches as long; a folder change refetches */
const FRESH_MS = 5 * 60_000;

/* read when the chat opens; markhor rows never wait */
export function useAgentCommands(conversationId: string, folder: string): AgentCommandList {
  const session = useAppSession();
  const query = useQuery({
    queryKey: [...envRootKey(session.environment.key), "agent-commands", conversationId, folder],
    queryFn: async (): Promise<AgentCommandsReply> => {
      const result = await session.api.listAgentCommands(conversationId);

      if (result.kind !== "ok") {
        throw new Error(failureMessage(result, session.reportUnauthorized));
      }

      return result.value;
    },
    staleTime: FRESH_MS,
    retry: false,
  });
  return agentCommandList(query.data, query.error);
}
