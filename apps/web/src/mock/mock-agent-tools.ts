import type { ApiResult } from "../api/zenro-api.ts";
import type { ProjectAgentToolsReply } from "../contract/agent-tools-contract.ts";
import type { AgentToolsApi } from "../agent-tools/agent-tools-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

/* a project with no entry is off */
const ENABLED = new WeakMap<MockJournal, Map<string, boolean>>();

function enabledMap(journal: MockJournal): Map<string, boolean> {
  const found = ENABLED.get(journal) ?? new Map<string, boolean>();

  ENABLED.set(journal, found);
  return found;
}

function replyFor(
  journal: MockJournal,
  projectId: string,
  enabled: boolean,
): ApiResult<ProjectAgentToolsReply> {
  const project = journal.workspace.projects.get(projectId);

  if (!project || project.removedAt !== null) {
    return rejection(journal, "not_found", "project not found");
  }

  return ok(200, { environment_id: journal.environmentId, project_id: projectId, enabled });
}

export function mockAgentToolsApi(journal: MockJournal, read: Run, write: Run): AgentToolsApi {
  return {
    getAgentTools: (projectId) =>
      read(() => replyFor(journal, projectId, enabledMap(journal).get(projectId) ?? false)),
    setAgentTools: (projectId, body) =>
      write(() => {
        const reply = replyFor(journal, projectId, body.enabled);

        if (reply.kind === "ok") {
          enabledMap(journal).set(projectId, body.enabled);
        }

        return reply;
      }),
  };
}
