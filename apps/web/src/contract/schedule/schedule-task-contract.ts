import { readExact, readUuid } from "../contract-reader.ts";
import {
  readSchedule,
  readScheduleTarget,
  type Schedule,
  type ScheduleTarget,
} from "./schedule-plan-contract.ts";
import { readScheduleRun, type ScheduleRunView } from "./schedule-run-contract.ts";

export const MAX_ENABLED_TASKS = 20;

const SCHEDULE_CREATORS = ["person", "agent"] as const;

export type ScheduleCreator = (typeof SCHEDULE_CREATORS)[number];

export type ScheduleTaskView = {
  task_id: string;
  name: string;
  prompt: string;
  schedule: Schedule;
  time_zone: string;
  target: ScheduleTarget;
  enabled: boolean;
  created_by: ScheduleCreator;
  version: number;
  next_due_at: string | null;
  /* why a task stopped itself or waits */
  paused_reason: string | null;
  catch_up_minutes: number;
  limit_guard_percent: number;
  /* set only on a limit-recovery resume */
  moved_on_seq: number | null;
  created_at: string;
  last_run: ScheduleRunView | null;
};

export type ScheduleTaskList = { environment_id: string; tasks: ScheduleTaskView[] };

export type ScheduleTaskReply = {
  environment_id: string;
  replayed: boolean;
  task: ScheduleTaskView;
};

/* a resume already waits for this turn */
export type ArmedResume = { task_id: string; resumes_at: string };

export type ResumeOffer = { run_id: string; resets_at: string; armed?: ArmedResume };

export type ResumeOfferReply = { environment_id: string; offer: ResumeOffer | null };

const TASK_KEYS = [
  "task_id",
  "name",
  "prompt",
  "schedule",
  "time_zone",
  "target",
  "enabled",
  "created_by",
  "version",
  "next_due_at",
  "paused_reason",
  "catch_up_minutes",
  "limit_guard_percent",
  "created_at",
  "last_run",
];

function readTask(value: unknown, path: string): ScheduleTaskView {
  const task = readExact(value, path, TASK_KEYS);
  const lastRun = task.raw("last_run");

  return {
    task_id: readUuid(task, "task_id"),
    name: task.str("name"),
    prompt: task.str("prompt"),
    schedule: readSchedule(task.raw("schedule"), `${path}.schedule`),
    time_zone: task.str("time_zone"),
    target: readScheduleTarget(task.raw("target"), `${path}.target`),
    enabled: task.bool("enabled"),
    created_by: task.oneOf("created_by", SCHEDULE_CREATORS),
    version: task.uint("version"),
    next_due_at: task.nullableStr("next_due_at"),
    paused_reason: task.nullableStr("paused_reason"),
    catch_up_minutes: task.uint("catch_up_minutes"),
    limit_guard_percent: task.uint("limit_guard_percent"),
    moved_on_seq: task.nullableUint("moved_on_seq"),
    created_at: task.str("created_at"),
    last_run: lastRun === null ? null : readScheduleRun(lastRun, `${path}.last_run`),
  };
}

export function readScheduleTaskList(value: unknown): ScheduleTaskList {
  const list = readExact(value, "schedule_tasks", ["environment_id", "tasks"]);

  return {
    environment_id: readUuid(list, "environment_id"),
    tasks: list
      .list("tasks")
      .map((item, index) => readTask(item, `schedule_tasks.tasks[${index}]`)),
  };
}

export function readScheduleTaskReply(value: unknown): ScheduleTaskReply {
  const reply = readExact(value, "schedule_task", ["environment_id", "replayed", "task"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    replayed: reply.bool("replayed"),
    task: readTask(reply.raw("task"), "schedule_task.task"),
  };
}

function readArmed(value: unknown): ArmedResume {
  const fields = readExact(value, "schedule_resume_offer.offer.armed", ["task_id", "resumes_at"]);

  return { task_id: readUuid(fields, "task_id"), resumes_at: fields.str("resumes_at") };
}

function readOffer(value: unknown): ResumeOffer {
  const fields = readExact(value, "schedule_resume_offer.offer", ["run_id", "resets_at"]);
  const armed = fields.raw("armed");
  const offer = { run_id: readUuid(fields, "run_id"), resets_at: fields.str("resets_at") };

  return armed === undefined ? offer : { ...offer, armed: readArmed(armed) };
}

export function readResumeOfferReply(value: unknown): ResumeOfferReply {
  const reply = readExact(value, "schedule_resume_offer", ["environment_id", "offer"]);
  const offer = reply.raw("offer");

  return {
    environment_id: readUuid(reply, "environment_id"),
    offer: offer === null ? null : readOffer(offer),
  };
}
