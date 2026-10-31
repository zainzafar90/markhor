import { chatPath, json, projectPath, queryString, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import {
  readImportStatusReply,
  readSessionImportedReply,
  readSessionList,
  type ImportSession,
  type ImportStatusReply,
  type SessionImportedReply,
  type SessionList,
} from "../contract/transfer/session-import-contract.ts";
import { readTodoListReply, type TodoListReply } from "../contract/run/todo-contract.ts";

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

export function createHttpImportApi(call: HttpCall): ImportApi {
  return {
    listSessions: (projectId, harness, cursor) => {
      return call(
        "GET",
        `${projectPath(projectId, "sessions")}${queryString({ harness, cursor })}`,
        json(readSessionList),
      );
    },
    importSession: (projectId, body) =>
      call("POST", projectPath(projectId, "sessions/import"), json(readSessionImportedReply), body),
    getImportStatus: (conversationId) =>
      call("GET", chatPath(conversationId, "import"), json(readImportStatusReply)),
    getTodos: (conversationId) =>
      call("GET", chatPath(conversationId, "todos"), json(readTodoListReply)),
  };
}
