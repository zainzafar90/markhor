import { chatPath, json, type HttpCall } from "../../api/http-call.ts";
import type { ApiResult } from "../../api/markhor-api.ts";
import {
  readAgentCommandsReply,
  type AgentCommandsReply,
} from "../../contract/agent/agent-commands-contract.ts";

export type AgentCommandsApi = {
  listAgentCommands(conversationId: string): Promise<ApiResult<AgentCommandsReply>>;
};

export function createHttpAgentCommandsApi(call: HttpCall): AgentCommandsApi {
  return {
    listAgentCommands: (conversationId) =>
      call("GET", chatPath(conversationId, "agent-commands"), json(readAgentCommandsReply)),
  };
}
