import type { ConversationSummary } from "../../contract/conversation/conversation-contract.ts";

type ProjectChat = Pick<
  ConversationSummary,
  "conversation_id" | "title" | "project_id" | "archived"
>;

export function projectPrChats(chats: readonly ProjectChat[], projectId: string): ProjectChat[] {
  return chats.filter((chat) => chat.project_id === projectId && !chat.archived);
}
