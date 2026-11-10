import type { MenuItem } from "../../ui/menu.tsx";
import { sideChat } from "./side-chat-store.ts";

/* none on small screens or for open chat */
export function sideMenuItems(
  conversationId: string,
  selected: string | null,
  desktop: boolean,
): MenuItem[] {
  if (!desktop || conversationId === selected) {
    return [];
  }

  return [
    {
      id: "side",
      label: "Open to the side",
      run: () => sideChat.open(selected, conversationId),
    },
  ];
}
