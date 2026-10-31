import { createContext, useContext } from "react";

import type { ChatGroup } from "./use-chat-group.ts";

/* null outside a composer: compare is not offered there */
export const ChatGroupContext = createContext<ChatGroup | null>(null);

export function useChatGroupContext(): ChatGroup | null {
  return useContext(ChatGroupContext);
}
