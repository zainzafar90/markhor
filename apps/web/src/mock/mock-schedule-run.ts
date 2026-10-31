import { uuidV7 } from "../api/uuid-v7.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import type {
  ScheduleRunReply,
  ScheduleRunView,
} from "../contract/schedule/schedule-run-contract.ts";
import type { ScheduleTaskView } from "../contract/schedule/schedule-task-contract.ts";
import { createMockConversation } from "./mock-conversation-create.ts";
import { nowIso, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { putRun, type MockScheduleState } from "./mock-schedule-state.ts";

const OPEN_STATES: readonly ScheduleRunView["state"][] = ["pending", "queued", "running"];

function baseRun(taskId: string): ScheduleRunView {
  return {
    run_id: uuidV7(),
    task_id: taskId,
    due_at: nowIso(),
    state: "queued",
    reason: null,
    conversation_id: null,
    command_id: null,
    ended_at: null,
  };
}

function chatFor(journal: MockJournal, task: ScheduleTaskView): string | null {
  const { target } = task;

  if (target.kind === "chat") {
    return target.conversation_id;
  }

  const conversationId = uuidV7();
  const created = createMockConversation(journal, {
    conversation_id: conversationId,
    title: task.name,
    cwd: null,
    harness: target.harness,
    project_id: target.project_id,
    mode: target.mode,
  });

  return created.kind === "ok" ? conversationId : null;
}

/* queued, then running, then done */
function advance(state: MockScheduleState, run: ScheduleRunView, stepMs: number): void {
  const wait = (ms: number, patch: Partial<ScheduleRunView>): void => {
    setTimeout(() => {
      const current = state.runs.get(run.task_id)?.find((each) => each.run_id === run.run_id);

      if (current) {
        putRun(state, { ...current, ...patch });
      }
    }, ms);
  };

  wait(stepMs, { state: "running" });
  wait(stepMs * 2, { state: "done", ended_at: nowIso() });
}

export function runNow(
  journal: MockJournal,
  state: MockScheduleState,
  taskId: string,
  stepDelayMs: number,
): ApiResult<ScheduleRunReply> {
  const task = state.tasks.get(taskId);

  if (!task) {
    return rejection(journal, "not_found", "unknown task");
  }

  const latest = state.runs.get(taskId)?.[0];

  if (latest && OPEN_STATES.includes(latest.state)) {
    const skipped = {
      ...baseRun(taskId),
      state: "skipped" as const,
      reason: "still running",
      ended_at: nowIso(),
    };

    putRun(state, skipped);
    return ok(201, { environment_id: journal.environmentId, run: skipped });
  }

  const conversationId = chatFor(journal, task);
  const run =
    conversationId === null
      ? { ...baseRun(taskId), state: "failed" as const, reason: "chat gone", ended_at: nowIso() }
      : { ...baseRun(taskId), conversation_id: conversationId, command_id: uuidV7() };

  putRun(state, run);

  if (conversationId !== null) {
    advance(state, run, Math.max(stepDelayMs * 10, 0));
  }

  return ok(201, { environment_id: journal.environmentId, run });
}
