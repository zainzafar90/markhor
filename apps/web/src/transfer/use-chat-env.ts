import { useQueries } from "@tanstack/react-query";

import { conversationsQuery } from "../conversations/use-conversations.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { chatEnvKey } from "./transfer-chat-env.ts";

/* the lists the sidebar already holds, asked for where a chat lives now */
export function useChatEnvKey(conversationId: string | null): string | null {
  const { sessions } = useEnvironments();
  const results = useQueries({ queries: sessions.map(conversationsQuery) });
  const lists = sessions.map((session, index) => ({
    envKey: session.environment.key,
    chats: results[index]?.data,
  }));

  return conversationId === null ? null : chatEnvKey(lists, conversationId);
}
