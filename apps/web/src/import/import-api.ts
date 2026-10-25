import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import type { Harness } from "../contract/harness-contract.ts";
import {
  readImportStatusReply,
  readSessionImportedReply,
  readSessionList,
  type ImportSession,
  type ImportStatusReply,
  type SessionImportedReply,
  type SessionList,
} from "../contract/session-import-contract.ts";
import { readTodoListReply, type TodoListReply } from "../contract/todo-contract.ts";

export type ImportApi = {
  listSessions(
    projectId: string,
    harness: Harness,
    cursor: string | null,
  ): Promise<ApiResult<SessionList>>;
  importSession(projectId: string, body: ImportSession): Promise<ApiResult<SessionImportedReply>>;
  getImportStatus(conversationId: string): Promise<ApiResult<ImportStatusReply>>;
  getTodos(conversationId: string): Promise<ApiResult<TodoListReply>>;
};

function project(projectId: string, action: string): string {
  return `/v1/projects/${encodeURIComponent(projectId)}/${action}`;
}

function chat(conversationId: string, action: string): string {
  return `/v1/conversations/${encodeURIComponent(conversationId)}/${action}`;
}

export function createHttpImportApi(call: HttpCall): ImportApi {
  return {
    listSessions: (projectId, harness, cursor) => {
      const query = new URLSearchParams({ harness });

      if (cursor !== null) {
        query.set("cursor", cursor);
      }

      return call("GET", `${project(projectId, "sessions")}?${query}`, json(readSessionList));
    },
    importSession: (projectId, body) =>
      call("POST", project(projectId, "sessions/import"), json(readSessionImportedReply), body),
    getImportStatus: (conversationId) =>
      call("GET", chat(conversationId, "import"), json(readImportStatusReply)),
    getTodos: (conversationId) =>
      call("GET", chat(conversationId, "todos"), json(readTodoListReply)),
  };
}
