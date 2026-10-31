import { json, projectPath, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readProjectAgentToolsReply,
  type ProjectAgentTools,
  type ProjectAgentToolsReply,
} from "../contract/agent/agent-tools-contract.ts";

export type AgentToolsApi = {
  getAgentTools(projectId: string): Promise<ApiResult<ProjectAgentToolsReply>>;
  setAgentTools(
    projectId: string,
    body: ProjectAgentTools,
  ): Promise<ApiResult<ProjectAgentToolsReply>>;
};

export function createHttpAgentToolsApi(call: HttpCall): AgentToolsApi {
  return {
    getAgentTools: (projectId) =>
      call("GET", projectPath(projectId, "agent-tools"), json(readProjectAgentToolsReply)),
    setAgentTools: (projectId, body) =>
      call("POST", projectPath(projectId, "agent-tools"), json(readProjectAgentToolsReply), body),
  };
}
