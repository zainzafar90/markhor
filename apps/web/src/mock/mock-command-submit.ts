import type { Receipt, SubmitCommand } from "../contract/run/command-contract.ts";
import { commandFingerprint } from "../contract/run/fingerprint-contract.ts";
import type { AcceptedReply, ErrorCode } from "../contract/conversation/reply-contract.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { modelIdProblem } from "../models/model-choices.ts";
import { claimMockAttachments } from "./mock-attachments.ts";
import { mockBriefFor } from "./mock-handoff-preview.ts";
import {
  emit,
  nowIso,
  type MockCommand,
  type MockConversation,
  type MockJournal,
} from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { rejectSteer, scheduleMockSteer } from "./mock-steer.ts";
import { titleFirstMessage } from "./mock-title.ts";
import { touchMockProject } from "./workspace/mock-chat-placement.ts";

/* what the agent reads for a files-only send */
const IMAGE_ONLY_TEXT = "See the attached image(s).";

function rejectNew(
  journal: MockJournal,
  conversation: MockConversation,
  body: SubmitCommand,
): { code: ErrorCode; message: string } | null {
  const modelProblem = body.settings.model === null ? null : modelIdProblem(body.settings.model);

  if (modelProblem !== null) {
    return { code: "invalid", message: modelProblem };
  }

  if (conversation.chatMove?.stage === "moving") {
    return { code: "chat_moving", message: `Moving to ${conversation.chatMove.machine}` };
  }

  if (body.kind === "steer") {
    return rejectSteer(journal, conversation, body);
  }

  const files = body.attachments ?? [];

  if (body.kind === "queue_next" && body.text.trim() === "" && files.length === 0) {
    return { code: "invalid", message: "text must not be empty" };
  }

  const brief = body.kind === "queue_next" ? mockBriefFor(conversation) : null;

  if (brief?.kind === "refused") {
    return { code: "handoff_too_long", message: brief.message };
  }

  if (body.kind === "interrupt" && conversation.activeRun?.runId !== body.expected_run_id) {
    return { code: "run_mismatch", message: "that run is not active" };
  }

  return null;
}

function receiptFor(
  journal: MockJournal,
  conversation: MockConversation,
  body: SubmitCommand,
  fingerprint: string,
): Receipt {
  return {
    command_id: body.command_id,
    conversation_id: conversation.id,
    kind: body.kind,
    fingerprint,
    queue_position: body.kind === "queue_next" ? conversation.queue.length + 1 : 0,
    seq: journal.seq + 1,
    revision: conversation.revision,
    accepted_at: nowIso(),
    settings_snapshot: {
      harness: conversation.harness,
      model: body.settings.model ?? conversation.defaultModel,
      cwd: conversation.cwd,
    },
  };
}

function resumeRetried(
  journal: MockJournal,
  conversation: MockConversation,
  body: SubmitCommand,
): void {
  if (body.retry_of === undefined || conversation.pausedBy !== body.retry_of) {
    return;
  }

  conversation.pausedReason = null;
  conversation.pausedBy = null;
  emit(
    journal,
    conversation,
    { runId: null, commandId: null },
    { type: "queue.resumed", data: { reason: "command resolved" } },
  );
}

/* identity first, then kind, then state */
export async function submitMockCommand(
  journal: MockJournal,
  conversationId: string,
  body: SubmitCommand,
  drain: (conversation: MockConversation) => void,
): Promise<ApiResult<AcceptedReply>> {
  const conversation = journal.conversations.get(conversationId);

  if (!conversation) {
    return rejection(journal, "not_found", "unknown conversation");
  }

  if (
    body.expected_environment_id !== null &&
    body.expected_environment_id !== journal.environmentId
  ) {
    return rejection(journal, "environment_mismatch", "this is a different backend");
  }

  const fingerprint = await commandFingerprint({
    conversation_id: conversationId,
    kind: body.kind,
    text: body.text,
    model: body.settings.model,
    expected_run_id: body.expected_run_id,
    attachments: body.attachments,
    images_as_files: body.images_as_files,
  });
  const existing = journal.commands.get(body.command_id);

  if (existing && existing.receipt.fingerprint !== fingerprint) {
    return rejection(
      journal,
      "command_id_conflict",
      "command_id was already used for a different command",
    );
  }

  if (existing) {
    resumeRetried(journal, conversation, body);

    return ok(200, {
      environment_id: journal.environmentId,
      replayed: true,
      receipt: existing.receipt,
      status: existing.status,
    });
  }

  const rejected = rejectNew(journal, conversation, body);

  if (rejected) {
    return rejection(journal, rejected.code, rejected.message);
  }

  const claimed = claimMockAttachments(journal, conversationId, body.attachments ?? []);

  if (!claimed.ok) {
    return rejection(journal, "invalid", claimed.message);
  }

  conversation.revision += 1;

  const receipt = receiptFor(journal, conversation, body, fingerprint);
  const agentText = body.text.trim() === "" ? IMAGE_ONLY_TEXT : body.text;
  const command: MockCommand = { receipt, text: agentText, status: "queued", runId: null };
  const refs = claimed.refs.length > 0 ? { attachments: claimed.refs } : {};

  journal.commands.set(body.command_id, command);
  emit(
    journal,
    conversation,
    { runId: null, commandId: body.command_id },
    { type: "command.accepted", data: { ...receipt, text: body.text, ...refs } },
  );
  titleFirstMessage(journal, conversation, body);
  touchMockProject(journal, conversation.projectId);

  if (body.kind === "interrupt") {
    command.status = "completed";
    conversation.activeRun?.stop();
  } else if (body.kind === "steer") {
    command.status = "steering";
    scheduleMockSteer(journal, conversation, command, drain);
  } else {
    resumeRetried(journal, conversation, body);
    conversation.queue.push(body.command_id);
    drain(conversation);
  }

  return ok(201, {
    environment_id: journal.environmentId,
    replayed: false,
    receipt,
    status: command.status,
  });
}
