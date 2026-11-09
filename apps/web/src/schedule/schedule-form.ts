import type { ConversationMode } from "../contract/conversation/conversation-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ScheduleTaskView } from "../contract/schedule/schedule-task-contract.ts";

export type ScheduleKind = "once" | "at_time" | "every";

export type EveryUnit = "minutes" | "hours";

export type TargetKind = "chat" | "new_chat";

export type ScheduleForm = {
  name: string;
  prompt: string;
  kind: ScheduleKind;
  onceAt: string;
  time: string;
  weekdays: number[];
  everyAmount: string;
  everyUnit: EveryUnit;
  timeZone: string;
  targetKind: TargetKind;
  conversationId: string;
  projectId: string;
  mode: ConversationMode;
  harness: Harness | null;
  acpAgent: string | null;
  model: string;
  effort: string;
  enabled: boolean;
  catchUpMinutes: number;
  limitGuardPercent: number;
};

const DEFAULT_CATCH_UP_MINUTES = 60;
const DEFAULT_LIMIT_GUARD_PERCENT = 95;

export function emptyForm(timeZone: string): ScheduleForm {
  return {
    name: "",
    prompt: "",
    kind: "at_time",
    onceAt: "",
    time: "09:00",
    weekdays: [1, 2, 3, 4, 5],
    everyAmount: "30",
    everyUnit: "minutes",
    timeZone,
    targetKind: "new_chat",
    conversationId: "",
    projectId: "",
    mode: "in_folder",
    harness: null,
    acpAgent: null,
    model: "",
    effort: "",
    enabled: true,
    catchUpMinutes: DEFAULT_CATCH_UP_MINUTES,
    limitGuardPercent: DEFAULT_LIMIT_GUARD_PERCENT,
  };
}

function everyFields(minutes: number): Pick<ScheduleForm, "everyAmount" | "everyUnit"> {
  if (minutes % 60 === 0) {
    return { everyAmount: String(minutes / 60), everyUnit: "hours" };
  }

  return { everyAmount: String(minutes), everyUnit: "minutes" };
}

function scheduleFields(task: ScheduleTaskView): Partial<ScheduleForm> {
  const { schedule } = task;

  switch (schedule.kind) {
    case "once": {
      return { kind: "once", onceAt: schedule.at };
    }
    case "at_time": {
      return { kind: "at_time", time: schedule.time, weekdays: schedule.weekdays };
    }
    case "every": {
      return { kind: "every", ...everyFields(schedule.minutes) };
    }
  }
}

function targetFields(task: ScheduleTaskView): Partial<ScheduleForm> {
  const { target } = task;

  if (target.kind === "chat") {
    return { targetKind: "chat", conversationId: target.conversation_id };
  }

  return {
    targetKind: "new_chat",
    projectId: target.project_id,
    mode: target.mode,
    harness: target.harness,
    acpAgent: target.acp_agent ?? null,
    model: target.model ?? "",
    effort: target.effort ?? "",
  };
}

export function formFromTask(task: ScheduleTaskView): ScheduleForm {
  return {
    ...emptyForm(task.time_zone),
    name: task.name,
    prompt: task.prompt,
    enabled: task.enabled,
    catchUpMinutes: task.catch_up_minutes,
    limitGuardPercent: task.limit_guard_percent,
    ...scheduleFields(task),
    ...targetFields(task),
  };
}
