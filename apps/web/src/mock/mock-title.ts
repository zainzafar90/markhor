import type { SubmitCommand } from "../contract/run/command-contract.ts";
import type {
  ConversationRenamedReply,
  RenameConversation,
} from "../contract/conversation/conversation-rename-contract.ts";
import type { ApiResult } from "../api/markhor-api.ts";
import { titleProblem } from "../conversations/conversation-title.ts";
import { emit, type MockConversation, type MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

const DEFAULT_TITLE = "New chat";
const MAX_AUTO_TITLE_CHARS = 60;
const NO_IDS = { runId: null, commandId: null };

function collapse(line: string): string {
  return line
    .split(/[\s\p{Cc}]+/u)
    .filter((word) => word !== "")
    .join(" ");
}

/* same rule as the server's auto title */
export function autoTitle(text: string): string | null {
  const line = text
    .split(/\r?\n/)
    .map(collapse)
    .find((each) => each !== "");

  if (line === undefined) {
    return null;
  }

  const chars = [...line];

  if (chars.length <= MAX_AUTO_TITLE_CHARS) {
    return line;
  }

  const head = chars.slice(0, MAX_AUTO_TITLE_CHARS).join("");
  const space = head.lastIndexOf(" ");
  const kept = space > 0 ? head.slice(0, space) : chars.slice(0, MAX_AUTO_TITLE_CHARS - 1).join("");

  return `${kept}…`;
}

function isFirstMessage(journal: MockJournal, conversation: MockConversation): boolean {
  const messages = [...journal.commands.values()].filter(
    (command) =>
      command.receipt.conversation_id === conversation.id && command.receipt.kind === "queue_next",
  );

  return messages.length === 1;
}

/* call after the command is recorded */
export function titleFirstMessage(
  journal: MockJournal,
  conversation: MockConversation,
  body: SubmitCommand,
): void {
  const title = autoTitle(body.text);
  const untouched = conversation.title === DEFAULT_TITLE && conversation.titleSource === null;

  if (body.kind !== "queue_next" || title === null || !untouched) {
    return;
  }

  if (!isFirstMessage(journal, conversation)) {
    return;
  }

  conversation.title = title;
  conversation.titleSource = "auto";
  emit(journal, conversation, NO_IDS, {
    type: "conversation.titled",
    data: { title, source: "auto" },
  });
}

export function renameMockConversation(
  journal: MockJournal,
  conversationId: string,
  body: RenameConversation,
): ApiResult<ConversationRenamedReply> {
  const problem = titleProblem(body.title);

  if (problem !== null) {
    return rejection(journal, "invalid", problem);
  }

  const conversation = journal.conversations.get(conversationId);

  if (!conversation) {
    return rejection(journal, "not_found", "conversation not found");
  }

  const title = body.title.trim();
  const replayed = conversation.title === title && conversation.titleSource === "user";

  if (!replayed) {
    conversation.title = title;
    conversation.titleSource = "user";
    emit(journal, conversation, NO_IDS, {
      type: "conversation.titled",
      data: { title, source: "user" },
    });
  }

  return ok(200, {
    environment_id: journal.environmentId,
    replayed,
    conversation_id: conversationId,
    title,
  });
}
