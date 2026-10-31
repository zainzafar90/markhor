import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";

export type EnvChats = { envKey: string; chats: readonly ConversationSummary[] | undefined };

/* which environment lists the chat; null: none has it loaded */
export function chatEnvKey(lists: readonly EnvChats[], conversationId: string): string | null {
  const found = lists.find((list) =>
    list.chats?.some((chat) => chat.conversation_id === conversationId),
  );

  return found?.envKey ?? null;
}
