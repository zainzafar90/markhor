import {
  MAX_EVERY_MINUTES,
  MIN_EVERY_MINUTES,
} from "../contract/schedule/schedule-plan-contract.ts";
import type { Schedule, ScheduleTarget } from "../contract/schedule/schedule-plan-contract.ts";
import { MAX_ENABLED_TASKS } from "../contract/schedule/schedule-task-contract.ts";
import type { MockJournal } from "./mock-journal.ts";
import { enabledCount, type MockScheduleState } from "./mock-schedule-state.ts";

export type MockPlan = {
  name: string;
  prompt: string;
  schedule: Schedule;
  time_zone: string;
  target: ScheduleTarget;
};

const TIME = /^([01]\d|2[0-3]):[0-5]\d$/;
const ONCE = /^\d{4}-\d{2}-\d{2}T([01]\d|2[0-3]):[0-5]\d$/;

function textProblem(name: string, text: string, max: number): string | null {
  const size = [...text.trim()].length;

  return size >= 1 && size <= max ? null : `${name} must be 1 to ${max} characters`;
}

function scheduleProblem(schedule: Schedule): string | null {
  switch (schedule.kind) {
    case "every": {
      const fits = schedule.minutes >= MIN_EVERY_MINUTES && schedule.minutes <= MAX_EVERY_MINUTES;

      return fits ? null : `every must be ${MIN_EVERY_MINUTES} to ${MAX_EVERY_MINUTES} minutes`;
    }
    case "once": {
      return ONCE.test(schedule.at) ? null : "once needs a local YYYY-MM-DDTHH:MM time";
    }
    case "at_time": {
      return TIME.test(schedule.time) ? null : "at_time needs a local HH:MM time";
    }
  }
}

function zoneProblem(timeZone: string): string | null {
  try {
    new Intl.DateTimeFormat("en", { timeZone }).resolvedOptions();
    return null;
  } catch (error) {
    if (error instanceof RangeError) {
      return `unknown time zone ${timeZone}`;
    }

    throw error;
  }
}

function targetProblem(journal: MockJournal, target: ScheduleTarget): string | null {
  if (target.kind === "chat") {
    return journal.conversations.has(target.conversation_id) ? null : "that chat does not exist";
  }

  return journal.workspace.projects.has(target.project_id) ? null : "that project does not exist";
}

export function planProblem(journal: MockJournal, plan: MockPlan): string | null {
  return (
    textProblem("name", plan.name, 80) ??
    textProblem("prompt", plan.prompt, 20_000) ??
    scheduleProblem(plan.schedule) ??
    zoneProblem(plan.time_zone) ??
    targetProblem(journal, plan.target)
  );
}

export function capProblem(state: MockScheduleState): string | null {
  return enabledCount(state) >= MAX_ENABLED_TASKS
    ? `at most ${MAX_ENABLED_TASKS} tasks can be enabled`
    : null;
}
