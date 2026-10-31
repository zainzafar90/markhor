import type { ApiResult } from "../api/markhor-api.ts";
import type { OkReply } from "../contract/conversation/reply-contract.ts";
import type {
  CreateScheduleTask,
  SetScheduleEnabled,
  UpdateScheduleTask,
} from "../contract/schedule/schedule-request-contract.ts";
import type { ScheduleTaskReply } from "../contract/schedule/schedule-task-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { capProblem, planProblem } from "./mock-schedule-rules.ts";
import { dueFor, newTask, putTask, type MockScheduleState } from "./mock-schedule-state.ts";

const CONFLICT = "this task was changed on another device";

function reply(journal: MockJournal, task: ScheduleTaskReply["task"], replayed: boolean) {
  return { environment_id: journal.environmentId, replayed, task };
}

export function createTask(
  journal: MockJournal,
  state: MockScheduleState,
  body: CreateScheduleTask,
): ApiResult<ScheduleTaskReply> {
  const existing = state.tasks.get(body.task_id);

  if (existing) {
    const same = state.created.get(body.task_id) === JSON.stringify(body);

    return same
      ? ok(200, reply(journal, existing, true))
      : rejection(journal, "command_id_conflict", "that task id belongs to a different task");
  }

  const problem = planProblem(journal, body) ?? (body.enabled ? capProblem(state) : null);

  if (problem !== null) {
    return rejection(journal, "invalid", problem);
  }

  const task = newTask(body, "person", Date.now());

  putTask(state, task);
  state.created.set(body.task_id, JSON.stringify(body));
  return ok(201, reply(journal, task, false));
}

export function updateTask(
  journal: MockJournal,
  state: MockScheduleState,
  taskId: string,
  body: UpdateScheduleTask,
): ApiResult<ScheduleTaskReply> {
  const task = state.tasks.get(taskId);

  if (!task) {
    return rejection(journal, "not_found", "unknown task");
  }

  if (task.version !== body.expected_version) {
    return rejection(journal, "settings_conflict", CONFLICT);
  }

  const problem = planProblem(journal, body);

  if (problem !== null) {
    return rejection(journal, "invalid", problem);
  }

  const edited = {
    ...task,
    name: body.name,
    prompt: body.prompt,
    schedule: body.schedule,
    time_zone: body.time_zone,
    target: body.target,
    catch_up_minutes: body.catch_up_minutes,
    limit_guard_percent: body.limit_guard_percent,
    version: task.version + 1,
  };
  const saved = { ...edited, next_due_at: dueFor(edited, Date.now()) };

  putTask(state, saved);
  return ok(200, reply(journal, saved, false));
}

export function setEnabled(
  journal: MockJournal,
  state: MockScheduleState,
  taskId: string,
  body: SetScheduleEnabled,
): ApiResult<ScheduleTaskReply> {
  const task = state.tasks.get(taskId);

  if (!task) {
    return rejection(journal, "not_found", "unknown task");
  }

  if (task.version !== body.expected_version) {
    return rejection(journal, "settings_conflict", CONFLICT);
  }

  const problem = body.enabled && !task.enabled ? capProblem(state) : null;

  if (problem !== null) {
    return rejection(journal, "invalid", problem);
  }

  const flipped = {
    ...task,
    enabled: body.enabled,
    paused_reason: null,
    version: task.version + 1,
  };
  const saved = { ...flipped, next_due_at: dueFor(flipped, Date.now()) };

  putTask(state, saved);
  return ok(200, reply(journal, saved, false));
}

export function deleteTask(
  journal: MockJournal,
  state: MockScheduleState,
  taskId: string,
): ApiResult<OkReply> {
  if (!state.tasks.delete(taskId)) {
    return rejection(journal, "not_found", "unknown task");
  }

  state.runs.delete(taskId);
  state.created.delete(taskId);
  return ok(200, { environment_id: journal.environmentId });
}
