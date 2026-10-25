import type { Receipt, SubmitCommand } from "../contract/command-contract.ts";
import { commandFingerprint } from "../contract/fingerprint-contract.ts";
import type { AcceptedReply, ErrorCode } from "../contract/reply-contract.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import { modelIdProblem } from "../models/model-choices.ts";
import {
  emit,
  nowIso,
  type MockCommand,
  type MockConversation,
  type MockJournal,
} from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { titleFirstMessage } from "./mock-title.ts";
import { touchMockProject } from "./workspace/mock-chat-placement.ts";

function rejectNew(
  conversation: MockConversation,
  body: SubmitCommand,
): { code: ErrorCode; message: string } | null {
  if (body.kind === "steer") {
    return { code: "unsupported", message: "steer is not supported in wave 1" };
  }

  const modelProblem = body.settings.model === null ? null : modelIdProblem(body.settings.model);

  if (modelProblem !== null) {
    return { code: "invalid", message: modelProblem };
  }

  if (body.kind === "queue_next" && body.text.trim() === "") {
    return { code: "invalid", message: "text must not be empty" };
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
    return ok(200, {
      environment_id: journal.environmentId,
      replayed: true,
      receipt: existing.receipt,
      status: existing.status,
    });
  }

  const rejected = rejectNew(conversation, body);

  if (rejected) {
    return rejection(journal, rejected.code, rejected.message);
  }

  conversation.revision += 1;

  const receipt = receiptFor(journal, conversation, body, fingerprint);
  const command: MockCommand = { receipt, text: body.text, status: "queued", runId: null };

  journal.commands.set(body.command_id, command);
  emit(
    journal,
    conversation,
    { runId: null, commandId: body.command_id },
    { type: "command.accepted", data: { ...receipt, text: body.text } },
  );
  titleFirstMessage(journal, conversation, body);
  touchMockProject(journal, conversation.projectId);

  if (body.kind === "interrupt") {
    command.status = "completed";
    conversation.activeRun?.stop();
  } else {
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
