import {
  readCreateScheduleTask,
  readResumeAtReset,
  readSetScheduleEnabled,
  readUpdateScheduleTask,
} from "./schedule-request-contract.ts";
import { readScheduleRunList, readScheduleRunReply } from "./schedule-run-contract.ts";
import {
  readResumeOfferReply,
  readScheduleTaskList,
  readScheduleTaskReply,
} from "./schedule-task-contract.ts";

export const SCHEDULE_READERS: Record<string, (value: unknown) => unknown> = {
  "schedule-task-create.json": readCreateScheduleTask,
  "schedule-task-create-acp.json": readCreateScheduleTask,
  "schedule-task-create-once.json": readCreateScheduleTask,
  "schedule-task-update.json": readUpdateScheduleTask,
  "schedule-task-enabled.json": readSetScheduleEnabled,
  "schedule-resume-request.json": readResumeAtReset,
  "reply-schedule-task.json": readScheduleTaskReply,
  "reply-schedule-tasks.json": readScheduleTaskList,
  "reply-schedule-run.json": readScheduleRunReply,
  "reply-schedule-runs.json": readScheduleRunList,
  "reply-schedule-resume-offer.json": readResumeOfferReply,
};

export const SCHEDULE_OPTIONAL: Record<string, readonly string[]> = {
  "reply-schedule-tasks.json": ["moved_on_seq"],
  "schedule-task-create-acp.json": ["acp_agent"],
};
