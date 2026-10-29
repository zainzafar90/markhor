export const FIND_BUTTON_ID = "chat-find-button";

/* after the palette closes and refocuses */
export function clickFindButton(): void {
  setTimeout(() => document.getElementById(FIND_BUTTON_ID)?.click(), 0);
}
