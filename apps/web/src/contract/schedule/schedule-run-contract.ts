import { readExact, readNullableUuid, readUuid } from "../contract-reader.ts";

export const SCHEDULE_RUN_STATES = [
  "pending",
  "queued",
  "running",
  "done",
  "failed",
  "skipped",
  "missed",
] as const;

export type ScheduleRunState = (typeof SCHEDULE_RUN_STATES)[number];

/* skipped, missed and failed say why */
export type ScheduleRunView = {
  run_id: string;
  task_id: string;
  due_at: string;
  state: ScheduleRunState;
  reason: string | null;
  conversation_id: string | null;
  command_id: string | null;
  ended_at: string | null;
};

/* newest first */
export type ScheduleRunList = {
  environment_id: string;
  task_id: string;
  runs: ScheduleRunView[];
};

export type ScheduleRunReply = { environment_id: string; run: ScheduleRunView };

export function readScheduleRun(value: unknown, path: string): ScheduleRunView {
  const run = readExact(value, path, [
    "run_id",
    "task_id",
    "due_at",
    "state",
    "reason",
    "conversation_id",
    "command_id",
    "ended_at",
  ]);

  return {
    run_id: readUuid(run, "run_id"),
    task_id: readUuid(run, "task_id"),
    due_at: run.str("due_at"),
    state: run.oneOf("state", SCHEDULE_RUN_STATES),
    reason: run.nullableStr("reason"),
    conversation_id: readNullableUuid(run, "conversation_id"),
    command_id: readNullableUuid(run, "command_id"),
    ended_at: run.nullableStr("ended_at"),
  };
}

export function readScheduleRunList(value: unknown): ScheduleRunList {
  const list = readExact(value, "schedule_runs", ["environment_id", "task_id", "runs"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    task_id: readUuid(list, "task_id"),
    runs: list
      .list("runs")
      .map((item, index) => readScheduleRun(item, `schedule_runs.runs[${index}]`)),
  };
}

export function readScheduleRunReply(value: unknown): ScheduleRunReply {
  const reply = readExact(value, "schedule_run", ["environment_id", "run"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    run: readScheduleRun(reply.raw("run"), "schedule_run.run"),
  };
}
