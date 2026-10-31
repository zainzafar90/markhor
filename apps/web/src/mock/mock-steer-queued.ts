import type { ApiResult } from "../api/markhor-api.ts";
import { userBlockId } from "../contract/run/block-ids.ts";
import type { SteerQueued } from "../contract/run/queue-edit-contract.ts";
import type { OkReply } from "../contract/conversation/reply-contract.ts";
import { emit, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { rejectSteer, scheduleMockSteer } from "./mock-steer.ts";

type Drain = (conversation: MockConversation) => void;

/* as the server: edit then promote, atomically */
export function steerMockQueued(
  journal: MockJournal,
  commandId: string,
  body: SteerQueued,
  drain: Drain,
): ApiResult<OkReply> {
  const command = journal.commands.get(commandId);
  const conversation = journal.conversations.get(command?.receipt.conversation_id ?? "");

  if (!command || !conversation) {
    return rejection(journal, "not_found", "unknown command");
  }

  if (
    body.expected_environment_id !== null &&
    body.expected_environment_id !== journal.environmentId
  ) {
    return rejection(journal, "environment_mismatch", "this is a different backend");
  }

  const steered = command.status === "steering" || command.status === "delivered";

  if (steered && command.runId === body.expected_run_id) {
    return ok(200, { environment_id: journal.environmentId });
  }

  if (command.status !== "queued") {
    return rejection(journal, "invalid", "only a queued message can be sent now");
  }

  const row = conversation.blocks.find((block) => block.block_id === userBlockId(commandId));
  const attachments = row?.kind === "user_text" ? (row.attachments ?? []) : [];
  const refused = rejectSteer(journal, conversation, { ...body, attachments });

  if (refused) {
    return rejection(journal, refused.code, refused.message);
  }

  if (command.text !== body.text) {
    command.text = body.text;
    emit(
      journal,
      conversation,
      { runId: null, commandId },
      { type: "command.edited", data: { text: body.text } },
    );
  }

  conversation.queue = conversation.queue.filter((id) => id !== commandId);
  command.status = "steering";
  command.runId = body.expected_run_id;
  emit(
    journal,
    conversation,
    { runId: body.expected_run_id, commandId },
    { type: "command.promoted", data: {} },
  );
  scheduleMockSteer(journal, conversation, command, drain);

  return ok(200, { environment_id: journal.environmentId });
}
