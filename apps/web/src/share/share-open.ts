import { createContext, useContext } from "react";

export type ShareStarter = (fromOrdinal: number | null) => void;

export const ShareStartContext = createContext<ShareStarter | null>(null);

export function useShareStart(): ShareStarter | null {
  return useContext(ShareStartContext);
}

export const SHARE_BUTTON_ID = "share-chat-button";

/* the palette clicks the header button by id */
export function clickShareButton(): void {
  document.getElementById(SHARE_BUTTON_ID)?.click();
}
