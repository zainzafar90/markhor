import { readExact, readUuid } from "../contract-reader.ts";
import {
  readSchedule,
  readScheduleTarget,
  type Schedule,
  type ScheduleTarget,
} from "./schedule-plan-contract.ts";

/* task_id is the client's; the same body replays */
export type CreateScheduleTask = {
  task_id: string;
  name: string;
  prompt: string;
  schedule: Schedule;
  time_zone: string;
  target: ScheduleTarget;
  enabled: boolean;
  catch_up_minutes: number;
  limit_guard_percent: number;
};

/* a stale expected_version is settings_conflict */
export type UpdateScheduleTask = {
  expected_version: number;
  name: string;
  prompt: string;
  schedule: Schedule;
  time_zone: string;
  target: ScheduleTarget;
  catch_up_minutes: number;
  limit_guard_percent: number;
};

export type SetScheduleEnabled = { expected_version: number; enabled: boolean };

export type ResumeAtReset = { task_id: string; run_id: string };

const PLAN_KEYS = ["name", "prompt", "schedule", "time_zone", "target"];
const LIMIT_KEYS = ["catch_up_minutes", "limit_guard_percent"];

export function readCreateScheduleTask(value: unknown): CreateScheduleTask {
  const body = readExact(value, "schedule_create", [
    "task_id",
    ...PLAN_KEYS,
    "enabled",
    ...LIMIT_KEYS,
  ]);

  return {
    task_id: readUuid(body, "task_id"),
    name: body.str("name"),
    prompt: body.str("prompt"),
    schedule: readSchedule(body.raw("schedule"), "schedule_create.schedule"),
    time_zone: body.str("time_zone"),
    target: readScheduleTarget(body.raw("target"), "schedule_create.target"),
    enabled: body.bool("enabled"),
    catch_up_minutes: body.uint("catch_up_minutes"),
    limit_guard_percent: body.uint("limit_guard_percent"),
  };
}

export function readUpdateScheduleTask(value: unknown): UpdateScheduleTask {
  const body = readExact(value, "schedule_update", [
    "expected_version",
    ...PLAN_KEYS,
    ...LIMIT_KEYS,
  ]);

  return {
    expected_version: body.uint("expected_version"),
    name: body.str("name"),
    prompt: body.str("prompt"),
    schedule: readSchedule(body.raw("schedule"), "schedule_update.schedule"),
    time_zone: body.str("time_zone"),
    target: readScheduleTarget(body.raw("target"), "schedule_update.target"),
    catch_up_minutes: body.uint("catch_up_minutes"),
    limit_guard_percent: body.uint("limit_guard_percent"),
  };
}

export function readSetScheduleEnabled(value: unknown): SetScheduleEnabled {
  const body = readExact(value, "schedule_enabled", ["expected_version", "enabled"]);

  return { expected_version: body.uint("expected_version"), enabled: body.bool("enabled") };
}

export function readResumeAtReset(value: unknown): ResumeAtReset {
  const body = readExact(value, "schedule_resume", ["task_id", "run_id"]);

  return { task_id: readUuid(body, "task_id"), run_id: readUuid(body, "run_id") };
}
