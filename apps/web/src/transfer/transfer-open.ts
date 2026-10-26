export const MOVE_BUTTON_ID = "move-chat-button";

/* the palette clicks the header button by id */
export function clickMoveButton(): void {
  document.getElementById(MOVE_BUTTON_ID)?.click();
}
