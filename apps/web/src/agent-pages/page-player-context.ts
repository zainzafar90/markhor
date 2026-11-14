import { createContext, useContext } from "react";

import type { PlayRequest, Playing } from "./page-player-state.ts";

export type PagePlayer = {
  /* the chat whose cards this player serves */
  conversationId: string;
  playing: Playing | null;
  /* opener gets focus back when the page closes */
  play(request: PlayRequest, opener: HTMLElement | null): void;
  close(): void;
  reload(): void;
  retitle(title: string): void;
  shown(path: string, blockId: string): void;
  returnFocus(): void;
};

/* null outside a chat: cards stay plain files */
export const PagePlayerContext = createContext<PagePlayer | null>(null);

export function usePagePlayer(): PagePlayer | null {
  return useContext(PagePlayerContext);
}
