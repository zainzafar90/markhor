import { json, queryString, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import {
  readAgentCliList,
  readAgentUpdate,
  readAgentUpdateReply,
  type AgentCliList,
  type AgentUpdateReply,
  type AgentUpdateView,
} from "../contract/agent-cli-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";

export type AgentsApi = {
  /* refresh asks for new probes; else the server's 10 minute cache answers */
  listAgents(refresh: boolean): Promise<ApiResult<AgentCliList>>;
  getAgentUpdate(harness: Harness): Promise<ApiResult<AgentUpdateView>>;
  startAgentUpdate(harness: Harness): Promise<ApiResult<AgentUpdateReply>>;
};

function updatePath(harness: Harness): string {
  return `/v1/agents/${encodeURIComponent(harness)}/update`;
}

export function createHttpAgentsApi(call: HttpCall): AgentsApi {
  return {
    listAgents: (refresh) => {
      const query = queryString({ refresh: refresh ? "true" : null });

      return call("GET", `/v1/agents${query}`, json(readAgentCliList));
    },
    getAgentUpdate: (harness) => call("GET", updatePath(harness), json(readAgentUpdate)),
    startAgentUpdate: (harness) =>
      call("POST", updatePath(harness), json(readAgentUpdateReply), {}),
  };
}
