import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";

type Chat = Pick<ConversationSummary, "conversation_id" | "status" | "project_id" | "worktree_id">;

/* same project and worktree share a folder */
export function agentWorksHere(
  chats: readonly Chat[] | undefined,
  conversationId: string,
): boolean {
  const mine = chats?.find((chat) => chat.conversation_id === conversationId);

  if (mine === undefined) {
    return false;
  }

  return (chats ?? []).some(
    (chat) =>
      chat.status === "running" &&
      (chat.conversation_id === conversationId ||
        (mine.project_id !== null &&
          chat.project_id === mine.project_id &&
          chat.worktree_id === mine.worktree_id)),
  );
}
