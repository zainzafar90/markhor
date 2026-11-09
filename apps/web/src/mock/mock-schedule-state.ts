import type { CreateScheduleTask } from "../contract/schedule/schedule-request-contract.ts";
import type { ScheduleRunView } from "../contract/schedule/schedule-run-contract.ts";
import type {
  ScheduleCreator,
  ScheduleTaskView,
} from "../contract/schedule/schedule-task-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import { nextDueAt } from "./mock-schedule-due.ts";

export type MockScheduleState = {
  tasks: Map<string, ScheduleTaskView>;
  runs: Map<string, ScheduleRunView[]>;
  created: Map<string, string>;
  resets: Map<string, string>;
};

const states = new WeakMap<MockJournal, MockScheduleState>();

export function scheduleStateOf(journal: MockJournal): MockScheduleState {
  const found = states.get(journal);

  if (found) {
    return found;
  }

  const fresh: MockScheduleState = {
    tasks: new Map(),
    runs: new Map(),
    created: new Map(),
    resets: new Map(),
  };

  states.set(journal, fresh);
  return fresh;
}

export function enabledCount(state: MockScheduleState): number {
  return [...state.tasks.values()].filter((task) => task.enabled).length;
}

/* next_due_at only exists while the task is on */
export function dueFor(task: ScheduleTaskView, nowMs: number): string | null {
  return task.enabled ? nextDueAt(task.schedule, task.time_zone, nowMs) : null;
}

export function newTask(
  body: CreateScheduleTask,
  createdBy: ScheduleCreator,
  nowMs: number,
): ScheduleTaskView {
  const task: ScheduleTaskView = {
    task_id: body.task_id,
    name: body.name,
    prompt: body.prompt,
    schedule: body.schedule,
    time_zone: body.time_zone,
    target: body.target,
    enabled: body.enabled,
    created_by: createdBy,
    version: 1,
    next_due_at: null,
    paused_reason: null,
    catch_up_minutes: body.catch_up_minutes,
    limit_guard_percent: body.limit_guard_percent,
    moved_on_seq: null,
    created_at: new Date(nowMs).toISOString().replace(/\.\d{3}Z$/, "Z"),
    last_run: null,
  };

  return { ...task, next_due_at: dueFor(task, nowMs) };
}

export function putTask(state: MockScheduleState, task: ScheduleTaskView): void {
  state.tasks.set(task.task_id, task);
}

export function putRun(state: MockScheduleState, run: ScheduleRunView): void {
  const runs = state.runs.get(run.task_id) ?? [];
  const at = runs.findIndex((each) => each.run_id === run.run_id);
  const next = at === -1 ? [run, ...runs] : runs.map((each, index) => (index === at ? run : each));
  const task = state.tasks.get(run.task_id);

  state.runs.set(run.task_id, next);

  if (task && next[0]?.run_id === run.run_id) {
    state.tasks.set(task.task_id, { ...task, last_run: run });
  }
}
