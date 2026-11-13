import { readArchiveReply } from "../contract/conversation/conversation-archive-contract.ts";
import { readConversationList } from "../contract/conversation/conversation-contract.ts";
import { readBrowsePage } from "../contract/workspace/browse-contract.ts";
import { readProjectList, readProjectReply } from "../contract/workspace/project-contract.ts";
import { readOkReply } from "../contract/conversation/reply-contract.ts";
import { chatPath, json, projectPath, type Decode, type HttpCall } from "./http-call.ts";
import { BROWSE_PAGE_LIMIT, PROJECT_PAGE_LIMIT, type WorkspaceCoreApi } from "./workspace-api.ts";

/* client waits past the server's git timeouts */
const GIT_MS = 60_000;
const CLONE_MS = 11 * 60_000;

const noContent: Decode<null> = () => ({ ok: true, value: null });

function pageQuery(q: string, cursor: string | null, limit: number): URLSearchParams {
  const query = new URLSearchParams({ limit: String(limit) });

  if (q !== "") {
    query.set("q", q);
  }

  if (cursor !== null) {
    query.set("cursor", cursor);
  }

  return query;
}

export function createHttpWorkspaceApi(call: HttpCall): WorkspaceCoreApi {
  return {
    listProjects: ({ q, cursor }) =>
      call(
        "GET",
        `/v1/projects?${pageQuery(q, cursor, PROJECT_PAGE_LIMIT)}`,
        json(readProjectList),
      ),
    createProject: (body) => call("POST", "/v1/projects", json(readProjectReply), body, GIT_MS),
    openProject: (body) => call("POST", "/v1/projects/open", json(readProjectReply), body),
    cloneProject: (body) =>
      call("POST", "/v1/projects/clone", json(readProjectReply), body, CLONE_MS),
    cancelClone: (projectId) => call("POST", projectPath(projectId, "clone-cancel"), noContent),
    updateProject: (projectId, body) =>
      call("POST", projectPath(projectId, "update"), json(readProjectReply), body),
    removeProject: (projectId) => call("POST", projectPath(projectId, "remove"), json(readOkReply)),
    browse: ({ path, q, cursor }) => {
      const query = pageQuery(q, cursor, BROWSE_PAGE_LIMIT);

      if (path !== "") {
        query.set("path", path);
      }

      return call("GET", `/v1/browse?${query}`, json(readBrowsePage));
    },
    listArchivedConversations: () =>
      call("GET", "/v1/conversations?archived=true", json(readConversationList)),
    archiveConversation: (conversationId, body) =>
      call("POST", chatPath(conversationId, "archive"), json(readArchiveReply), body, GIT_MS),
    unarchiveConversation: (conversationId) =>
      call("POST", chatPath(conversationId, "unarchive"), json(readArchiveReply)),
  };
}
