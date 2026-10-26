import { createContext, useContext } from "react";

/* the open chat's way to start a share; null: this view cannot share */
export type ShareStarter = (fromOrdinal: number | null) => void;

export const ShareStartContext = createContext<ShareStarter | null>(null);

export function useShareStart(): ShareStarter | null {
  return useContext(ShareStartContext);
}

export const SHARE_BUTTON_ID = "share-chat-button";

/* the palette reaches the header button the way find does */
export function clickShareButton(): void {
  document.getElementById(SHARE_BUTTON_ID)?.click();
}
