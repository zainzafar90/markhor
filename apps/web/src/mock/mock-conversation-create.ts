import type {
  ConversationCreatedReply,
  CreateConversation,
} from "../contract/conversation-contract.ts";
import type { Harness } from "../contract/harness-contract.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import { emit, nowIso, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

export function newMockConversation(body: CreateConversation, harness: Harness): MockConversation {
  return {
    id: body.conversation_id,
    title: body.title ?? "New chat",
    titleSource: null,
    cwd: body.cwd ?? `/mock/scratch/${body.conversation_id}`,
    requestedTitle: body.title,
    requestedCwd: body.cwd,
    harness,
    blocks: [],
    positions: new Map(),
    queue: [],
    pausedReason: null,
    activeRun: null,
    revision: 0,
    lastActivityAt: nowIso(),
  };
}

function sameBody(existing: MockConversation, body: CreateConversation, harness: Harness): boolean {
  return (
    existing.requestedTitle === body.title &&
    existing.requestedCwd === body.cwd &&
    existing.harness === harness
  );
}

/* idempotent by id; a different body conflicts */
export function createMockConversation(
  journal: MockJournal,
  body: CreateConversation,
): ApiResult<ConversationCreatedReply> {
  const harness = body.harness ?? journal.harnesses[0];

  if (harness === undefined || !journal.harnesses.includes(harness)) {
    return rejection(journal, "unsupported", `harness ${body.harness} is not enabled`);
  }

  const existing = journal.conversations.get(body.conversation_id);

  if (existing && !sameBody(existing, body, harness)) {
    return rejection(
      journal,
      "conversation_id_conflict",
      "conversation_id was used with a different body",
    );
  }

  const conversation = existing ?? newMockConversation(body, harness);

  if (!existing) {
    journal.conversations.set(conversation.id, conversation);
    emit(
      journal,
      conversation,
      { runId: null, commandId: null },
      {
        type: "conversation.created",
        data: {
          title: conversation.title,
          default_model: "default",
          cwd: conversation.cwd,
          harness,
          project_id: null,
        },
      },
    );
  }

  return ok(existing ? 200 : 201, {
    environment_id: journal.environmentId,
    replayed: existing !== undefined,
    conversation_id: conversation.id,
    title: conversation.title,
    cwd: conversation.cwd,
    default_model: "default",
    harness,
    project_id: null,
    worktree_id: null,
  });
}
