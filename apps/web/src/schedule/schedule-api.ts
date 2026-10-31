import { chatPath, json, queryString, type HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { readOkReply, type OkReply } from "../contract/conversation/reply-contract.ts";
import type {
  CreateScheduleTask,
  ResumeAtReset,
  SetScheduleEnabled,
  UpdateScheduleTask,
} from "../contract/schedule/schedule-request-contract.ts";
import {
  readScheduleRunList,
  readScheduleRunReply,
  type ScheduleRunList,
  type ScheduleRunReply,
} from "../contract/schedule/schedule-run-contract.ts";
import {
  readResumeOfferReply,
  readScheduleTaskList,
  readScheduleTaskReply,
  type ResumeOfferReply,
  type ScheduleTaskList,
  type ScheduleTaskReply,
} from "../contract/schedule/schedule-task-contract.ts";

export const RUN_HISTORY_LIMIT = 20;

export type ScheduleApi = {
  listScheduleTasks(): Promise<ApiResult<ScheduleTaskList>>;
  createScheduleTask(body: CreateScheduleTask): Promise<ApiResult<ScheduleTaskReply>>;
  updateScheduleTask(
    taskId: string,
    body: UpdateScheduleTask,
  ): Promise<ApiResult<ScheduleTaskReply>>;
  setScheduleEnabled(
    taskId: string,
    body: SetScheduleEnabled,
  ): Promise<ApiResult<ScheduleTaskReply>>;
  /* the same id on every retry of one click */
  runScheduleTaskNow(taskId: string, operationId: string): Promise<ApiResult<ScheduleRunReply>>;
  deleteScheduleTask(taskId: string): Promise<ApiResult<OkReply>>;
  listScheduleRuns(taskId: string, limit: number): Promise<ApiResult<ScheduleRunList>>;
  getResumeOffer(conversationId: string): Promise<ApiResult<ResumeOfferReply>>;
  resumeAtReset(conversationId: string, body: ResumeAtReset): Promise<ApiResult<ScheduleTaskReply>>;
};

function taskPath(taskId: string, tail: string): string {
  return `/v1/schedule/tasks/${encodeURIComponent(taskId)}/${tail}`;
}

export function createHttpScheduleApi(call: HttpCall): ScheduleApi {
  return {
    listScheduleTasks: () => call("GET", "/v1/schedule/tasks", json(readScheduleTaskList)),
    createScheduleTask: (body) =>
      call("POST", "/v1/schedule/tasks", json(readScheduleTaskReply), body),
    updateScheduleTask: (taskId, body) =>
      call("POST", taskPath(taskId, "update"), json(readScheduleTaskReply), body),
    setScheduleEnabled: (taskId, body) =>
      call("POST", taskPath(taskId, "enabled"), json(readScheduleTaskReply), body),
    runScheduleTaskNow: (taskId, operationId) =>
      call("POST", taskPath(taskId, "run-now"), json(readScheduleRunReply), {
        operation_id: operationId,
      }),
    deleteScheduleTask: (taskId) => call("POST", taskPath(taskId, "remove"), json(readOkReply), {}),
    listScheduleRuns: (taskId, limit) => {
      const query = queryString({ limit: String(limit) });

      return call("GET", `${taskPath(taskId, "runs")}${query}`, json(readScheduleRunList));
    },
    getResumeOffer: (conversationId) =>
      call("GET", chatPath(conversationId, "schedule/resume"), json(readResumeOfferReply)),
    resumeAtReset: (conversationId, body) =>
      call("POST", chatPath(conversationId, "schedule/resume"), json(readScheduleTaskReply), body),
  };
}
