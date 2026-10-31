import assert from "node:assert/strict";

import type { CreateScheduleTask } from "../contract/schedule/schedule-request-contract.ts";
import type { ScheduleTaskView } from "../contract/schedule/schedule-task-contract.ts";
import { createMockApi, type MockApi } from "./mock-api.ts";
import { seedConversation } from "./mock-seed.ts";

export const TASK = "01920000-0000-7000-8000-00000000d001";

export function scheduleSetup(): { api: MockApi; chat: string } {
  const api = createMockApi({ stepDelayMs: 20 });
  const chat = seedConversation(api, "Flaky queue test", []);

  return { api, chat };
}

export function createBody(
  chat: string,
  patch: Partial<CreateScheduleTask> = {},
): CreateScheduleTask {
  return {
    task_id: TASK,
    name: "Morning CI check",
    prompt: "Check CI.",
    schedule: { kind: "at_time", time: "09:00", weekdays: [1, 2, 3, 4, 5] },
    time_zone: "Europe/London",
    target: { kind: "chat", conversation_id: chat },
    enabled: true,
    catch_up_minutes: 60,
    limit_guard_percent: 95,
    ...patch,
  };
}

export async function tasksOf(api: MockApi): Promise<ScheduleTaskView[]> {
  const listed = await api.listScheduleTasks();

  assert.equal(listed.kind, "ok");
  return listed.kind === "ok" ? listed.value.tasks : [];
}

export async function later(ms: number): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, ms));
}
