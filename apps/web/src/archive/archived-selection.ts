import type { AppSession } from "../app/app-session.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { mapPool } from "./archived-pool.ts";
import { chatMoveNote } from "../transfer/transfer-chat-state.ts";

export type ArchivedEntry = { session: AppSession; chat: ConversationSummary };

/* moved-away chats restore from the other machine */
export function isRestorable(entry: ArchivedEntry): boolean {
  return chatMoveNote(entry.chat.chat_move)?.kind !== "moved-away";
}

export function restorableIds(entries: readonly ArchivedEntry[]): string[] {
  return entries.filter(isRestorable).map((entry) => entry.chat.conversation_id);
}

export function chosenEntries(
  entries: readonly ArchivedEntry[],
  chosen: ReadonlySet<string>,
): ArchivedEntry[] {
  return entries.filter((entry) => isRestorable(entry) && chosen.has(entry.chat.conversation_id));
}

const UNARCHIVE_AT_ONCE = 4;

/* no batch route; four at a time */
export async function unarchiveEntries(
  entries: readonly ArchivedEntry[],
): Promise<{ restored: ArchivedEntry[]; failed: ArchivedEntry[] }> {
  const results = await mapPool(entries, UNARCHIVE_AT_ONCE, async (entry) => ({
    entry,
    result: await entry.session.api.unarchiveConversation(entry.chat.conversation_id),
  }));

  return {
    restored: results.filter(({ result }) => result.kind === "ok").map(({ entry }) => entry),
    failed: results.filter(({ result }) => result.kind !== "ok").map(({ entry }) => entry),
  };
}
