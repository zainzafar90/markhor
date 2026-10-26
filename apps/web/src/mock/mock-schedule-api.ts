import type { ApiResult } from "../api/zenro-api.ts";
import type { ScheduleApi } from "../schedule/schedule-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { resumeAtReset, resumeOffer } from "./mock-schedule-resume.ts";
import { runNow } from "./mock-schedule-run.ts";
import { scheduleStateOf } from "./mock-schedule-state.ts";
import { createTask, deleteTask, setEnabled, updateTask } from "./mock-schedule-write.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

export function mockScheduleApi(
  journal: MockJournal,
  read: Run,
  write: Run,
  stepDelayMs: number,
): ScheduleApi {
  const state = scheduleStateOf(journal);

  return {
    listScheduleTasks: () =>
      read(() =>
        ok(200, {
          environment_id: journal.environmentId,
          tasks: [...state.tasks.values()].toReversed(),
        }),
      ),
    createScheduleTask: (body) => write(() => createTask(journal, state, body)),
    updateScheduleTask: (taskId, body) => write(() => updateTask(journal, state, taskId, body)),
    setScheduleEnabled: (taskId, body) => write(() => setEnabled(journal, state, taskId, body)),
    runScheduleTaskNow: (taskId) => write(() => runNow(journal, state, taskId, stepDelayMs)),
    deleteScheduleTask: (taskId) => write(() => deleteTask(journal, state, taskId)),
    listScheduleRuns: (taskId, limit) =>
      read(() =>
        state.tasks.has(taskId)
          ? ok(200, {
              environment_id: journal.environmentId,
              task_id: taskId,
              runs: (state.runs.get(taskId) ?? []).slice(0, limit),
            })
          : rejection(journal, "not_found", "unknown task"),
      ),
    getResumeOffer: (conversationId) => read(() => resumeOffer(journal, state, conversationId)),
    resumeAtReset: (conversationId, body) =>
      write(() => resumeAtReset(journal, state, conversationId, body)),
  };
}
