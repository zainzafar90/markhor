import { clickFindButton } from "../../find/find-button.ts";
import type { ActionId } from "../../palette/palette-item.ts";
import { clickShareButton } from "../../share/share-open.ts";
import { clickMoveButton } from "../../transfer/transfer-open.ts";

export type ChatClickAction = Extract<ActionId, "find-in-chat" | "share-chat" | "move-chat">;

const CLICKS: Record<ChatClickAction, () => void> = {
  "find-in-chat": clickFindButton,
  "share-chat": clickShareButton,
  "move-chat": clickMoveButton,
};

export function runChatClick(action: ChatClickAction): void {
  CLICKS[action]();
}
