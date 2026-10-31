import { createContext, use } from "react";

export type DiffChat = { conversationId: string; envLabel: string };

export const DiffChatContext = createContext<DiffChat | null>(null);

export function useDiffChat(): DiffChat {
  const chat = use(DiffChatContext);

  if (chat === null) {
    throw new Error("a turn diff needs its diff pane");
  }

  return chat;
}
