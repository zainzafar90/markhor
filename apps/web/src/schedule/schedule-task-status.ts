import type { ScheduleTaskView } from "../contract/schedule/schedule-task-contract.ts";
import { formatInstant } from "./schedule-describe.ts";

export const WAITING_FOR_OK = "waiting for your OK";

export type TaskStatus =
  | { kind: "agent_waiting" }
  | { kind: "paused"; reason: string | null }
  | { kind: "scheduled"; next: string | null };

export function taskStatus(task: ScheduleTaskView): TaskStatus {
  if (task.enabled) {
    const next = task.next_due_at === null ? null : formatInstant(task.next_due_at, task.time_zone);

    return { kind: "scheduled", next };
  }

  if (task.created_by === "agent" && task.paused_reason === WAITING_FOR_OK) {
    return { kind: "agent_waiting" };
  }

  return { kind: "paused", reason: task.paused_reason };
}

function dueMs(task: ScheduleTaskView): number {
  return task.next_due_at === null ? Number.POSITIVE_INFINITY : Date.parse(task.next_due_at);
}

export function nextRunForChat(
  tasks: readonly ScheduleTaskView[],
  conversationId: string,
): ScheduleTaskView | null {
  const aimed = tasks.filter(
    (task) =>
      task.enabled &&
      task.next_due_at !== null &&
      task.target.kind === "chat" &&
      task.target.conversation_id === conversationId,
  );

  return aimed.reduce<ScheduleTaskView | null>(
    (soonest, task) => (soonest === null || dueMs(task) < dueMs(soonest) ? task : soonest),
    null,
  );
}

export function chatClockLabel(task: ScheduleTaskView): string {
  const when =
    task.next_due_at === null ? "none due" : formatInstant(task.next_due_at, task.time_zone);

  return `Next scheduled run: ${when} (${task.name})`;
}
