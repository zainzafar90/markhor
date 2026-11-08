import { chatPath, json, projectPath, queryString, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import {
  readImportCandidates,
  readImportStatusReply,
  readSessionImportedReply,
  readSessionList,
  type ImportCandidates,
  type ImportSession,
  type ImportStatusReply,
  type SessionImportedReply,
  type SessionList,
} from "../contract/transfer/session-import-contract.ts";
import { readTodoListReply, type TodoListReply } from "../contract/run/todo-contract.ts";

export type ImportApi = {
  /* scans session files; only when asked */
  importCandidates(): Promise<ApiResult<ImportCandidates>>;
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
    importCandidates: () => call("GET", "/v1/import/candidates", json(readImportCandidates)),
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
