import type { ApiResult } from "../api/markhor-api.ts";
import type { Block } from "../contract/run/block-contract.ts";
import type { ResumeAtReset } from "../contract/schedule/schedule-request-contract.ts";
import type {
  ResumeOfferReply,
  ScheduleTaskReply,
} from "../contract/schedule/schedule-task-contract.ts";
import type { MockConversation, MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { newTask, putTask, type MockScheduleState } from "./mock-schedule-state.ts";

const RESET_AFTER_MS = 2 * 3_600_000;

type RunStatusBlock = Extract<Block, { kind: "run_status" }>;

function limitStop(conversation: MockConversation): RunStatusBlock | null {
  const last = conversation.blocks.at(-1);

  return last?.kind === "run_status" && last.reason === "usage_limit" ? last : null;
}

function resetFor(state: MockScheduleState, runId: string): string {
  const known = state.resets.get(runId);

  if (known !== undefined) {
    return known;
  }

  const minute = Math.ceil((Date.now() + RESET_AFTER_MS) / 60_000) * 60_000;
  const reset = new Date(minute).toISOString().replace(/\.\d{3}Z$/, "Z");

  state.resets.set(runId, reset);
  return reset;
}

export function resumeOffer(
  journal: MockJournal,
  state: MockScheduleState,
  conversationId: string,
): ApiResult<ResumeOfferReply> {
  const conversation = journal.conversations.get(conversationId);

  if (!conversation) {
    return rejection(journal, "not_found", "unknown conversation");
  }

  const stop = limitStop(conversation);
  const runId = stop?.run_id ?? null;
  const offer = runId === null ? null : { run_id: runId, resets_at: resetFor(state, runId) };

  return ok(200, { environment_id: journal.environmentId, offer });
}

export function resumeAtReset(
  journal: MockJournal,
  state: MockScheduleState,
  conversationId: string,
  body: ResumeAtReset,
): ApiResult<ScheduleTaskReply> {
  const conversation = journal.conversations.get(conversationId);
  const existing = state.tasks.get(body.task_id);

  if (existing) {
    return ok(200, { environment_id: journal.environmentId, replayed: true, task: existing });
  }

  if (!conversation) {
    return rejection(journal, "not_found", "unknown conversation");
  }

  if (limitStop(conversation)?.run_id !== body.run_id) {
    return rejection(journal, "run_mismatch", "that run is no longer the chat's last");
  }

  const task = newTask(
    {
      task_id: body.task_id,
      name: `Resume: ${conversation.title}`,
      prompt: "Continue where you left off.",
      schedule: { kind: "once", at: resetFor(state, body.run_id).slice(0, 16) },
      time_zone: "UTC",
      target: { kind: "chat", conversation_id: conversationId },
      enabled: true,
      catch_up_minutes: 60,
      limit_guard_percent: 95,
    },
    "person",
    Date.now(),
  );

  putTask(state, task);
  return ok(201, { environment_id: journal.environmentId, replayed: false, task });
}
