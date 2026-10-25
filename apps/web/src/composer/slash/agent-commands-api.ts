import { json, type HttpCall } from "../../api/http-call.ts";
import type { ApiResult } from "../../api/zenro-api.ts";
import {
  readAgentCommandsReply,
  type AgentCommandsReply,
} from "../../contract/agent-commands-contract.ts";

export type AgentCommandsApi = {
  listAgentCommands(conversationId: string): Promise<ApiResult<AgentCommandsReply>>;
};

export function createHttpAgentCommandsApi(call: HttpCall): AgentCommandsApi {
  return {
    listAgentCommands: (conversationId) =>
      call(
        "GET",
        `/v1/conversations/${encodeURIComponent(conversationId)}/agent-commands`,
        json(readAgentCommandsReply),
      ),
  };
}
