import { useQuery } from "@tanstack/react-query";

import { failureMessage } from "../../api/zenro-api.ts";
import { useAppSession } from "../../app/app-context.tsx";
import type { AgentCommand, AgentCommandsReply } from "../../contract/agent-commands-contract.ts";
import { envRootKey } from "../../environments/env-query-keys.ts";

export type AgentCommandList = { commands: readonly AgentCommand[]; note: string | null };

/* the server caches as long; a folder change refetches */
const FRESH_MS = 5 * 60_000;
const NONE: readonly AgentCommand[] = [];

/* read when the chat opens; zenro rows never wait */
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
  const reply = query.data;

  if (reply === undefined) {
    const note = query.error
      ? `Agent commands unavailable: ${query.error.message}`
      : "Loading agent commands…";

    return { commands: NONE, note };
  }

  if (reply.commands === null) {
    return { commands: NONE, note: `Agent commands unavailable: ${reply.problem ?? "unknown"}` };
  }

  return {
    commands: reply.commands,
    note: reply.problem === null ? null : "Agent commands may be out of date",
  };
}
