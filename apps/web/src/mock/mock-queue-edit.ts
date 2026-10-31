import type { ApiResult } from "../api/markhor-api.ts";
import { userBlockId } from "../contract/run/block-ids.ts";
import type { EditCommand, MoveCommand, QueueMove } from "../contract/run/queue-edit-contract.ts";
import type { OkReply } from "../contract/conversation/reply-contract.ts";
import type { QueueApi } from "../queue/queue-api.ts";
import { emit, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";
import { steerMockQueued } from "./mock-steer-queued.ts";

type Write = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

type Queued = { conversation: MockConversation; commandId: string };

function queued(journal: MockJournal, commandId: string): Queued | string {
  const command = journal.commands.get(commandId);
  const conversation = journal.conversations.get(command?.receipt.conversation_id ?? "");

  if (!command || !conversation) {
    return "no queue_next command with that id";
  }

  if (command.status !== "queued") {
    return "only a queued message can change; this one already started";
  }

  return { conversation, commandId };
}

function done(journal: MockJournal): ApiResult<OkReply> {
  return ok(200, { environment_id: journal.environmentId });
}

function edit(journal: MockJournal, commandId: string, body: EditCommand): ApiResult<OkReply> {
  const found = queued(journal, commandId);

  if (typeof found === "string" || body.text.trim() === "") {
    return rejection(journal, "invalid", typeof found === "string" ? found : "needs text");
  }

  const command = journal.commands.get(commandId);

  if (command && command.text !== body.text) {
    command.text = body.text;
    emit(
      journal,
      found.conversation,
      { runId: null, commandId },
      {
        type: "command.edited",
        data: body,
      },
    );
  }

  return done(journal);
}

/* as the server: old slots, new order */
function move(journal: MockJournal, commandId: string, body: MoveCommand): ApiResult<OkReply> {
  const found = queued(journal, commandId);

  if (typeof found === "string") {
    return rejection(journal, "invalid", found);
  }

  const { conversation } = found;
  const others = conversation.queue.filter((id) => id !== commandId);
  const at = body.before === null ? others.length : others.indexOf(body.before);
  const before = body.before === commandId ? conversation.queue.indexOf(commandId) : at;

  if (before < 0) {
    return rejection(journal, "invalid", "move target is not a queued message here");
  }

  const order = others.toSpliced(before, 0, commandId);
  const ordinalOf = (id: string): number =>
    conversation.blocks.find((block) => block.block_id === userBlockId(id))?.ordinal ?? 0;
  const ordinals = conversation.queue.map(ordinalOf).toSorted((left, right) => left - right);
  const moves: QueueMove[] = order
    .map((id, index) => ({
      command_id: id,
      queue_position: index + 1,
      ordinal: ordinals[index] ?? 0,
    }))
    .filter((each) => ordinalOf(each.command_id) !== each.ordinal);

  conversation.queue = order;

  if (moves.length > 0) {
    emit(
      journal,
      conversation,
      { runId: null, commandId },
      { type: "queue.reordered", data: { moves } },
    );
  }

  return done(journal);
}

export function mockQueueApi(
  journal: MockJournal,
  write: Write,
  drain: (conversation: MockConversation) => void,
): QueueApi {
  return {
    steerQueued: (commandId, body) => write(() => steerMockQueued(journal, commandId, body, drain)),
    editCommand: (commandId, body) => write(() => edit(journal, commandId, body)),
    moveCommand: (commandId, body) => write(() => move(journal, commandId, body)),
  };
}
