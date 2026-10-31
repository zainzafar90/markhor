import { useQuery } from "@tanstack/react-query";

import type { AppSession } from "../app/app-session.ts";
import type { ChatGroupView } from "../contract/conversation/chat-group-contract.ts";
import type { ConversationSummary } from "../contract/conversation/conversation-contract.ts";
import { conversationsQuery } from "../conversations/use-conversations.ts";
import { chatGroupsQuery } from "./chat-group-queries.ts";

export type CompareLoad =
  | { kind: "loading" }
  | { kind: "failed"; message: string; retry(): void }
  | { kind: "closed" }
  | { kind: "ready"; group: ChatGroupView; chats: ReadonlyMap<string, ConversationSummary> };

export function useCompareGroup(session: AppSession, groupId: string): CompareLoad {
  const groups = useQuery(chatGroupsQuery(session));
  const chats = useQuery(conversationsQuery(session));

  if (groups.isError) {
    return { kind: "failed", message: groups.error.message, retry: () => void groups.refetch() };
  }

  if (chats.isError) {
    return { kind: "failed", message: chats.error.message, retry: () => void chats.refetch() };
  }

  if (groups.data === undefined || chats.data === undefined) {
    return { kind: "loading" };
  }

  const group = groups.data.find((each) => each.group_id === groupId);

  if (group === undefined) {
    return { kind: "closed" };
  }

  return {
    kind: "ready",
    group,
    chats: new Map(chats.data.map((chat) => [chat.conversation_id, chat])),
  };
}
