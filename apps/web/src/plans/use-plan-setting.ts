import { useConversations } from "../conversations/use-conversations.ts";
import { useChatSetting, type ChatSetting } from "../models/use-chat-setting.ts";

/* shares the saver the composer's plan button uses */
export function usePlanSetting(conversationId: string): ChatSetting {
  const chats = useConversations();
  const saved = chats.data?.find((chat) => chat.conversation_id === conversationId)?.plan ?? null;

  return useChatSetting(conversationId, "plan", saved, "off");
}
