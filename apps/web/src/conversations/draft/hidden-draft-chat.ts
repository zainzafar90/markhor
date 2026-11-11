import type { ConversationSummary } from "../../contract/conversation/conversation-contract.ts";

/* must match the server's default title */
const DEFAULT_TITLE = "New chat";

export type DraftRecord = {
  created(id: string): boolean;
  sent(id: string): boolean;
};

/* made here, never sent or changed */
export function isHiddenDraft(chat: ConversationSummary, record: DraftRecord): boolean {
  const id = chat.conversation_id;

  return (
    record.created(id) &&
    !record.sent(id) &&
    !chat.archived &&
    chat.status === "idle" &&
    chat.output_seq === 0 &&
    chat.last_run_outcome === undefined &&
    chat.title === DEFAULT_TITLE &&
    chat.pending_ask === undefined &&
    chat.pending_switch === undefined &&
    chat.chat_move === undefined &&
    chat.started_by === undefined &&
    !chat.marks.pinned &&
    chat.marks.snooze === null
  );
}

export function withoutDrafts(
  chats: ConversationSummary[] | undefined,
  record: DraftRecord,
): ConversationSummary[] | null {
  return chats === undefined ? null : chats.filter((chat) => !isHiddenDraft(chat, record));
}
