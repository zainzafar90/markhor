import { readMarkChange, readMarksReply } from "../conversation/conversation-marks-contract.ts";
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
  "reply-schedule-resume-offer-armed.json": readResumeOfferReply,
  "conversation-mark-auto-resume.json": readMarkChange,
  "reply-marks-auto-resume.json": readMarksReply,
};

export const SCHEDULE_OPTIONAL: Record<string, readonly string[]> = {
  "reply-schedule-resume-offer-armed.json": ["armed"],
  "reply-marks-auto-resume.json": ["auto_resume"],
  "reply-schedule-tasks.json": ["moved_on_seq"],
  "schedule-task-create-acp.json": ["acp_agent"],
};
