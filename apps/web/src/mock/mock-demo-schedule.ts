import { uuidV7 } from "../api/uuid-v7.ts";
import type { CreateScheduleTask } from "../contract/schedule/schedule-request-contract.ts";
import type { ScheduleRunView } from "../contract/schedule/schedule-run-contract.ts";
import { WAITING_FOR_OK } from "../schedule/schedule-task-status.ts";
import type { MockApi } from "./mock-api.ts";
import { seedConversation } from "./mock-seed.ts";
import {
  newTask,
  putRun,
  putTask,
  scheduleStateOf,
  type MockScheduleState,
} from "./mock-schedule-state.ts";

export type ScheduleDemoTargets = { markhor: string; site: string };

const HOUR_MS = 3_600_000;
const LIMIT_CHAT = "Hit the usage limit";

function body(
  name: string,
  partial: Pick<CreateScheduleTask, "schedule" | "target" | "enabled"> &
    Partial<Pick<CreateScheduleTask, "time_zone">>,
): CreateScheduleTask {
  return {
    task_id: uuidV7(),
    name,
    prompt: `${name}: check and report what changed.`,
    time_zone: "Europe/London",
    catch_up_minutes: 60,
    limit_guard_percent: 95,
    ...partial,
  };
}

function runOf(
  taskId: string,
  hoursAgo: number,
  patch: Pick<ScheduleRunView, "state" | "reason" | "conversation_id">,
): ScheduleRunView {
  const due = new Date(Date.now() - hoursAgo * HOUR_MS).toISOString().replace(/\.\d{3}Z$/, "Z");

  return {
    run_id: uuidV7(),
    task_id: taskId,
    due_at: due,
    command_id: null,
    ended_at: patch.state === "done" || patch.state === "failed" ? due : null,
    ...patch,
  };
}

function seedHistory(state: MockScheduleState, taskId: string, chat: string | null): void {
  const runs = [
    runOf(taskId, 72, { state: "failed", reason: "server restarted", conversation_id: null }),
    runOf(taskId, 48, { state: "done", reason: null, conversation_id: chat }),
    runOf(taskId, 24, { state: "done", reason: null, conversation_id: chat }),
  ];

  runs.forEach((run) => putRun(state, run));
}

function chatTitled(api: MockApi, title: string): string | null {
  const found = [...api.server.journal.conversations.values()].find((chat) => chat.title === title);

  return found?.id ?? null;
}

function seedLimitChat(api: MockApi): void {
  const id = seedConversation(api, LIMIT_CHAT, [
    { prompt: "Refactor the queue drain.", reply: "Started on the drain rules, then…" },
  ]);
  const chat = api.server.journal.conversations.get(id);
  const last = chat?.blocks.at(-1);

  if (chat && last?.kind === "run_status") {
    chat.blocks[chat.blocks.length - 1] = {
      ...last,
      status: "failed",
      error: "usage limit reached",
      reason: "usage_limit",
    };
  }
}

export function seedScheduleDemo(api: MockApi, targets: ScheduleDemoTargets): void {
  const state = scheduleStateOf(api.server.journal);
  const flaky = chatTitled(api, "Flaky queue test");
  const now = Date.now();
  const ci = newTask(
    body("Morning CI check", {
      schedule: { kind: "at_time", time: "09:00", weekdays: [1, 2, 3, 4, 5] },
      target: newChat(targets.markhor, "in_folder"),
      enabled: true,
    }),
    "person",
    now,
  );
  const deps = newTask(
    body("Hourly dependency check", {
      schedule: { kind: "every", minutes: 60 },
      target: newChat(targets.site, "worktree"),
      enabled: true,
    }),
    "person",
    now,
  );
  const changelog = newTask(
    body("Draft the weekly changelog", {
      schedule: { kind: "at_time", time: "16:00", weekdays: [5] },
      target: newChat(targets.markhor, "worktree"),
      enabled: false,
    }),
    "agent",
    now,
  );

  [ci, deps, { ...changelog, paused_reason: WAITING_FOR_OK }].forEach((task) =>
    putTask(state, task),
  );
  seedHistory(state, ci.task_id, flaky);
  putRun(
    state,
    runOf(deps.task_id, 1, { state: "skipped", reason: "still running", conversation_id: null }),
  );

  if (flaky !== null) {
    putTask(
      state,
      newTask(
        body("Nudge the flaky test chat", {
          schedule: { kind: "at_time", time: "17:30", weekdays: [] },
          target: { kind: "chat", conversation_id: flaky },
          enabled: true,
        }),
        "person",
        now,
      ),
    );
  }

  seedLimitChat(api);
}

function newChat(projectId: string, mode: "in_folder" | "worktree") {
  return {
    kind: "new_chat",
    project_id: projectId,
    mode,
    harness: null,
    model: null,
    effort: null,
  } as const;
}
