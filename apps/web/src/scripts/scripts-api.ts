import { chatPath, json, projectPath, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import {
  readProjectScripts,
  readScriptRunList,
  readScriptRunReply,
  type ProjectScripts,
  type ScriptRunList,
  type ScriptRunReply,
  type SetProjectScripts,
  type StartScriptRun,
} from "../contract/workspace/project-script-contract.ts";

export type ScriptsApi = {
  getProjectScripts(projectId: string): Promise<ApiResult<ProjectScripts>>;
  setProjectScripts(projectId: string, body: SetProjectScripts): Promise<ApiResult<ProjectScripts>>;
  listScriptRuns(conversationId: string): Promise<ApiResult<ScriptRunList>>;
  startScriptRun(conversationId: string, body: StartScriptRun): Promise<ApiResult<ScriptRunReply>>;
  stopScriptRun(runId: string): Promise<ApiResult<ScriptRunReply>>;
};

export function createHttpScriptsApi(call: HttpCall): ScriptsApi {
  const id = encodeURIComponent;

  return {
    getProjectScripts: (projectId) =>
      call("GET", projectPath(projectId, "scripts"), json(readProjectScripts)),
    setProjectScripts: (projectId, body) =>
      call("POST", projectPath(projectId, "scripts"), json(readProjectScripts), body),
    listScriptRuns: (conversationId) =>
      call("GET", chatPath(conversationId, "script-runs"), json(readScriptRunList)),
    startScriptRun: (conversationId, body) =>
      call("POST", chatPath(conversationId, "script-runs"), json(readScriptRunReply), body),
    stopScriptRun: (runId) =>
      call("POST", `/v1/script-runs/${id(runId)}/stop`, json(readScriptRunReply), {}),
  };
}
