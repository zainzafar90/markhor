import { createContext, useContext } from "react";

export type ContinueChat = (text: string) => void;

export const ContinueChatContext = createContext<ContinueChat | null>(null);

export function useContinueChat(): ContinueChat | null {
  return useContext(ContinueChatContext);
}
