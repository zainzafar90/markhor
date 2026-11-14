import { json, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import {
  readBackgroundTasksReply,
  type BackgroundTasksReply,
  type BackgroundTasksSettings,
} from "../contract/conversation/background-tasks-contract.ts";

const PATH = "/v1/settings/background-tasks";

export type BackgroundTasksApi = {
  getBackgroundTasks(): Promise<ApiResult<BackgroundTasksReply>>;
  setBackgroundTasks(settings: BackgroundTasksSettings): Promise<ApiResult<BackgroundTasksReply>>;
};

export function createHttpBackgroundTasksApi(call: HttpCall): BackgroundTasksApi {
  return {
    getBackgroundTasks: () => call("GET", PATH, json(readBackgroundTasksReply)),
    setBackgroundTasks: (settings) => call("POST", PATH, json(readBackgroundTasksReply), settings),
  };
}
