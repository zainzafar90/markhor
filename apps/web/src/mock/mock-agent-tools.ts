import type { ApiResult } from "../api/api-result.ts";
import type {
  ProjectAgentTools,
  ProjectAgentToolsReply,
} from "../contract/agent/agent-tools-contract.ts";
import type { AgentToolsApi } from "../agent-tools/agent-tools-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

const OFF: ProjectAgentTools = { enabled: false, show: false, own_mcp: false };

/* a project with no entry is off */
const ENABLED = new WeakMap<MockJournal, Map<string, ProjectAgentTools>>();

function enabledMap(journal: MockJournal): Map<string, ProjectAgentTools> {
  const found = ENABLED.get(journal) ?? new Map<string, ProjectAgentTools>();

  ENABLED.set(journal, found);
  return found;
}

function replyFor(
  journal: MockJournal,
  projectId: string,
  tools: ProjectAgentTools,
): ApiResult<ProjectAgentToolsReply> {
  const project = journal.workspace.projects.get(projectId);

  if (!project || project.removedAt !== null) {
    return rejection(journal, "not_found", "project not found");
  }

  return ok(200, { environment_id: journal.environmentId, project_id: projectId, ...tools });
}

export function mockAgentToolsApi(journal: MockJournal, read: Run, write: Run): AgentToolsApi {
  return {
    getAgentTools: (projectId) =>
      read(() => replyFor(journal, projectId, enabledMap(journal).get(projectId) ?? OFF)),
    setAgentTools: (projectId, body) =>
      write(() => {
        const reply = replyFor(journal, projectId, body);

        if (reply.kind === "ok") {
          enabledMap(journal).set(projectId, body);
        }

        return reply;
      }),
  };
}
