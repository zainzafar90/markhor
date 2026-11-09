import type { ScheduleTaskView } from "../contract/schedule/schedule-task-contract.ts";
import { emptyForm, type ScheduleForm } from "./schedule-form.ts";

export const TASK_ID = "01920000-0000-7000-8000-00000000d001";
export const CHAT_ID = "01920000-0000-7000-8000-00000000c001";
export const PROJECT_ID = "01920000-0000-7000-8000-000000001001";

/* a person's weekday task into a new chat */
export function taskFixture(patch: Partial<ScheduleTaskView> = {}): ScheduleTaskView {
  return {
    task_id: TASK_ID,
    name: "Morning CI check",
    prompt: "Check CI on main and summarise any failures.",
    schedule: { kind: "at_time", time: "09:00", weekdays: [1, 2, 3, 4, 5] },
    time_zone: "Europe/London",
    target: {
      kind: "new_chat",
      project_id: PROJECT_ID,
      mode: "in_folder",
      harness: null,
      model: null,
      effort: null,
    },
    enabled: true,
    created_by: "person",
    version: 5,
    next_due_at: "2026-10-28T09:00:00Z",
    paused_reason: null,
    catch_up_minutes: 60,
    limit_guard_percent: 95,
    moved_on_seq: null,
    created_at: "2026-10-20T08:00:00Z",
    last_run: null,
    ...patch,
  };
}

export function formFixture(patch: Partial<ScheduleForm> = {}): ScheduleForm {
  return {
    ...emptyForm("Europe/London"),
    name: "Morning CI check",
    prompt: "Check CI.",
    projectId: PROJECT_ID,
    ...patch,
  };
}
