import { json, queryString, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import {
  readAgentCliList,
  readAgentUpdate,
  readAgentUpdateReply,
  type AgentCliList,
  type AgentUpdateReply,
  type AgentUpdateView,
} from "../contract/agent/agent-cli-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";

/* with-latest asks npm; only the Agents card */
export type AgentsScope = "installed" | "with-latest";

export type AgentsApi = {
  listAgents(refresh: boolean, scope?: AgentsScope): Promise<ApiResult<AgentCliList>>;
  getAgentUpdate(harness: Harness): Promise<ApiResult<AgentUpdateView>>;
  startAgentUpdate(harness: Harness): Promise<ApiResult<AgentUpdateReply>>;
};

function updatePath(harness: Harness): string {
  return `/v1/agents/${encodeURIComponent(harness)}/update`;
}

export function createHttpAgentsApi(call: HttpCall): AgentsApi {
  return {
    listAgents: (refresh, scope = "installed") => {
      const query = queryString({
        refresh: refresh ? "true" : null,
        latest: scope === "with-latest" ? "true" : null,
      });

      return call("GET", `/v1/agents${query}`, json(readAgentCliList));
    },
    getAgentUpdate: (harness) => call("GET", updatePath(harness), json(readAgentUpdate)),
    startAgentUpdate: (harness) =>
      call("POST", updatePath(harness), json(readAgentUpdateReply), {}),
  };
}
